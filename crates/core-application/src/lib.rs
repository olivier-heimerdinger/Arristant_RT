//! Couche applicative (Cas d'usage) d'Assistant R.T.
//!
//! Orchestre les entités de `core-domain` et les Ports sans connaître
//! les détails d'implémentation (Tauri, Axum, SQLite, PostgreSQL, etc.).

pub mod ai;
pub mod files;
pub mod folders;
pub mod gantt;
pub mod health;
pub mod notes;
pub mod projects;
pub mod search;
pub mod tickets;
pub mod workspaces;
