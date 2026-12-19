//! dev-cleaner : logique métier, sans interface graphique.
//!
//! Ce crate ne dépend d'aucune bibliothèque externe : la détection, la
//! configuration, le nettoyage et le rapport reposent uniquement sur la
//! bibliothèque standard. L'application reste légère et toute la logique
//! est testable sans afficher la moindre fenêtre.

pub mod clean;
pub mod config;
pub mod report;
pub mod rules;
pub mod scan;
pub mod sizefmt;
pub mod tools;
