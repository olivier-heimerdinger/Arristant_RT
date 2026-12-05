# Contrat d'Interface (API REST Axum & Commandes IPC Tauri 2)

Conformément à l'[ADR-0001](../02_architecture/adr/0001-dual-runtime-tauri-axum.md), le frontend SvelteKit consomme exactement les mêmes DTO JSON quel que soit le mode d'exécution.

---

## 1. Santé du Système (`SystemHealth`)

| Mode Webservice (REST Axum) | Mode Desktop (IPC Tauri 2) |
| :--- | :--- |
| `GET /api/v1/health` | `invoke("get_health")` |

**Réponse JSON (`200 OK`) :**
```json
{
  "status": "ok",
  "version": "0.1.0",
  "runtime": "webservice (axum)",
  "database_engine": "postgres",
  "search_engine": "meilisearch (podman)",
  "storage_backend": "rustfs (s3)",
  "stt_provider": "whisper (self-hosted)",
  "ai_provider": "ollama (local)"
}
```

---

## 2. Projets Techniques (`Project`)

### Lister les projets actifs
- **REST** : `GET /api/v1/projects`
- **Tauri IPC** : `invoke("list_projects")`
- **Réponse** : `Project[]`

### Créer un projet
- **REST** : `POST /api/v1/projects`
- **Tauri IPC** : `invoke("create_project", { input })`
- **Corps (`CreateProjectInput`)** :
```json
{
  "key": "INFRA",
  "name": "Infrastructure Core",
  "description": "Serveurs, Podman et supervision",
  "color": "#1e87f0"
}
```
- **Codes d'erreur** :
  - `400 Bad Request` : clé invalide (2 à 10 caractères alphanumériques) ou nom vide.
  - `409 Conflict` : clé projet déjà existante.

### Archiver (soft-delete) un projet
- **REST** : `DELETE /api/v1/projects/{id}`
- **Tauri IPC** : `invoke("delete_project", { id })`
- **Réponse** : `204 No Content`
