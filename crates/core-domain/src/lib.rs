//! Domaine métier pur d'Assistant R.T.
//!
//! Cette crate ne dépend d'aucune base de données, d'aucun framework web
//! ni d'aucun SDK externe. Elle définit les entités unifiées, les erreurs
//! métier et les Traits (Ports) implémentés par les adaptateurs `infra-*`.

pub mod entities;
pub mod error;
pub mod ports;
