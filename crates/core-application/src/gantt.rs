use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use core_domain::entities::ticket::{DependencyType, TaskDependency, Ticket};
use core_domain::error::{DomainError, DomainResult};
use core_domain::ports::repositories::TicketRepository;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateDependencyInput {
    pub project_id: Uuid,
    pub predecessor_id: Uuid,
    pub successor_id: Uuid,
    pub dependency_type: Option<DependencyType>,
    pub lag_minutes: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduleConflict {
    pub predecessor_id: Uuid,
    pub successor_id: Uuid,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GanttSchedule {
    pub tasks: Vec<Ticket>,
    pub dependencies: Vec<TaskDependency>,
    pub critical_task_ids: Vec<Uuid>,
    pub conflicts: Vec<ScheduleConflict>,
}

/// Détecte si l'ajout d'une arête `predecessor -> successor` crée un cycle dans le graphe.
pub fn would_create_cycle(
    dependencies: &[TaskDependency],
    predecessor_id: Uuid,
    successor_id: Uuid,
) -> bool {
    if predecessor_id == successor_id {
        return true;
    }
    let mut adj: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
    for dep in dependencies {
        adj.entry(dep.predecessor_id).or_default().push(dep.successor_id);
    }
    // Si on peut déjà atteindre predecessor_id depuis successor_id, l'ajout crée un cycle.
    let mut stack = vec![successor_id];
    let mut visited = HashSet::new();
    while let Some(node) = stack.pop() {
        if node == predecessor_id {
            return true;
        }
        if visited.insert(node) {
            if let Some(neighbors) = adj.get(&node) {
                stack.extend(neighbors.iter().copied());
            }
        }
    }
    false
}

/// Calcule le chemin critique (plus longue chaîne pondérée par la durée des tâches).
pub fn compute_critical_path(tasks: &[Ticket], dependencies: &[TaskDependency]) -> Vec<Uuid> {
    if tasks.is_empty() {
        return Vec::new();
    }

    let duration_of = |t: &Ticket| -> i64 {
        if t.is_milestone {
            return 0;
        }
        if let (Some(s), Some(e)) = (t.start_date, t.due_date) {
            let mins = (e - s).num_minutes();
            if mins > 0 {
                return mins;
            }
        }
        i64::from(t.estimated_minutes.unwrap_or(480)).max(60)
    };

    let task_map: HashMap<Uuid, i64> = tasks.iter().map(|t| (t.id, duration_of(t))).collect();
    let mut succ: HashMap<Uuid, Vec<Uuid>> = HashMap::new();
    let mut in_deg: HashMap<Uuid, usize> = tasks.iter().map(|t| (t.id, 0)).collect();

    for dep in dependencies {
        if task_map.contains_key(&dep.predecessor_id) && task_map.contains_key(&dep.successor_id) {
            succ.entry(dep.predecessor_id).or_default().push(dep.successor_id);
            *in_deg.entry(dep.successor_id).or_insert(0) += 1;
        }
    }

    // Tri topologique (Kahn)
    let mut queue: Vec<Uuid> = in_deg
        .iter()
        .filter(|(_, &d)| d == 0)
        .map(|(&id, _)| id)
        .collect();
    let mut topo = Vec::new();
    while let Some(u) = queue.pop() {
        topo.push(u);
        if let Some(neighbors) = succ.get(&u) {
            for &v in neighbors {
                if let Some(d) = in_deg.get_mut(&v) {
                    *d = d.saturating_sub(1);
                    if *d == 0 {
                        queue.push(v);
                    }
                }
            }
        }
    }

    let mut dist: HashMap<Uuid, i64> = HashMap::new();
    let mut prev: HashMap<Uuid, Uuid> = HashMap::new();

    for &u in &topo {
        let base = *dist.get(&u).unwrap_or(&task_map[&u]);
        dist.entry(u).or_insert(base);
        if let Some(neighbors) = succ.get(&u) {
            for &v in neighbors {
                let candidate = base + task_map[&v];
                if candidate > *dist.get(&v).unwrap_or(&0) {
                    dist.insert(v, candidate);
                    prev.insert(v, u);
                }
            }
        }
    }

    let Some((&end_node, _)) = dist.iter().max_by_key(|(_, &d)| d) else {
        return Vec::new();
    };

    let mut path = vec![end_node];
    let mut curr = end_node;
    while let Some(&p) = prev.get(&curr) {
        path.push(p);
        curr = p;
    }
    path.reverse();
    path
}

/// Détecte les conflits de dates (ex: dépendance FS où le successeur démarre avant la fin du prédécesseur).
pub fn detect_conflicts(tasks: &[Ticket], dependencies: &[TaskDependency]) -> Vec<ScheduleConflict> {
    let by_id: HashMap<Uuid, &Ticket> = tasks.iter().map(|t| (t.id, t)).collect();
    let mut conflicts = Vec::new();

    for dep in dependencies {
        let (Some(pred), Some(succ)) = (by_id.get(&dep.predecessor_id), by_id.get(&dep.successor_id)) else {
            continue;
        };

        match dep.dependency_type {
            DependencyType::FS => {
                if let (Some(pred_end), Some(succ_start)) = (pred.due_date, succ.start_date) {
                    if succ_start < pred_end {
                        conflicts.push(ScheduleConflict {
                            predecessor_id: pred.id,
                            successor_id: succ.id,
                            message: format!(
                                "Conflit FS : {} démarre avant la fin de {}",
                                succ.code, pred.code
                            ),
                        });
                    }
                }
            }
            DependencyType::SS => {
                if let (Some(pred_start), Some(succ_start)) = (pred.start_date, succ.start_date) {
                    if succ_start < pred_start {
                        conflicts.push(ScheduleConflict {
                            predecessor_id: pred.id,
                            successor_id: succ.id,
                            message: format!(
                                "Conflit SS : {} démarre avant {}",
                                succ.code, pred.code
                            ),
                        });
                    }
                }
            }
            DependencyType::FF => {
                if let (Some(pred_end), Some(succ_end)) = (pred.due_date, succ.due_date) {
                    if succ_end < pred_end {
                        conflicts.push(ScheduleConflict {
                            predecessor_id: pred.id,
                            successor_id: succ.id,
                            message: format!(
                                "Conflit FF : {} se termine avant {}",
                                succ.code, pred.code
                            ),
                        });
                    }
                }
            }
            DependencyType::SF => {}
        }
    }

    conflicts
}

/// Service applicatif Gantt / MS Project.
pub struct GanttService {
    ticket_repo: Arc<dyn TicketRepository>,
}

impl GanttService {
    pub fn new(ticket_repo: Arc<dyn TicketRepository>) -> Self {
        Self { ticket_repo }
    }

    pub async fn get_schedule(&self, project_id: Uuid) -> DomainResult<GanttSchedule> {
        let tasks = self.ticket_repo.list_tickets(project_id).await?;
        let dependencies = self.ticket_repo.list_dependencies(project_id).await?;
        let critical_task_ids = compute_critical_path(&tasks, &dependencies);
        let conflicts = detect_conflicts(&tasks, &dependencies);

        Ok(GanttSchedule {
            tasks,
            dependencies,
            critical_task_ids,
            conflicts,
        })
    }

    pub async fn create_dependency(&self, input: CreateDependencyInput) -> DomainResult<TaskDependency> {
        let existing = self.ticket_repo.list_dependencies(input.project_id).await?;
        if would_create_cycle(&existing, input.predecessor_id, input.successor_id) {
            return Err(DomainError::Validation(
                "Impossible d'ajouter cette dépendance : elle créerait une boucle circulaire.".into(),
            ));
        }

        let dep = TaskDependency {
            id: Uuid::now_v7(),
            predecessor_id: input.predecessor_id,
            successor_id: input.successor_id,
            dependency_type: input.dependency_type.unwrap_or(DependencyType::FS),
            lag_minutes: input.lag_minutes.unwrap_or(0),
        };
        self.ticket_repo.create_dependency(&dep).await
    }

    pub async fn delete_dependency(&self, id: Uuid) -> DomainResult<()> {
        self.ticket_repo.delete_dependency(id).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cycle_detection_blocks_loops() {
        let a = Uuid::now_v7();
        let b = Uuid::now_v7();
        let deps = vec![TaskDependency {
            id: Uuid::now_v7(),
            predecessor_id: a,
            successor_id: b,
            dependency_type: DependencyType::FS,
            lag_minutes: 0,
        }];
        assert!(would_create_cycle(&deps, b, a));
        assert!(would_create_cycle(&deps, a, a));
        assert!(!would_create_cycle(&deps, a, Uuid::now_v7()));
    }
}
