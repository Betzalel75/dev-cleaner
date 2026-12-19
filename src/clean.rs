//! Suppression effective ou simulée (dry-run) des artefacts sélectionnés.

use crate::scan::Artifact;
use std::fs;
use std::path::Path;

/// Résultat de la tentative de suppression d'un artefact.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// Répertoire supprimé.
    Deleted,
    /// Mode simulation : rien n'a été touché.
    Simulated,
    /// Échec, avec le message d'erreur.
    Failed(String),
}

/// Résultat de nettoyage pour un artefact, pour le rapport.
#[derive(Debug, Clone)]
pub struct CleanResult {
    pub path: std::path::PathBuf,
    pub project: String,
    pub ecosystem: String,
    pub toolchain: String,
    pub kind: String,
    pub size: u64,
    pub outcome: Outcome,
}

/// Supprime (ou simule la suppression de) chaque artefact, dans l'ordre.
///
/// En mode dry-run, aucun fichier n'est touché : chaque artefact est
/// simplement rapporté comme simulé. C'est ce comportement que les tests de
/// sécurité vérifient en priorité.
pub fn clean_items(
    artifacts: &[Artifact],
    dry_run: bool,
    mut on_progress: impl FnMut(usize, usize, &Path),
) -> Vec<CleanResult> {
    let total = artifacts.len();
    artifacts
        .iter()
        .enumerate()
        .map(|(index, artifact)| {
            on_progress(index + 1, total, &artifact.path);
            let outcome = if dry_run {
                Outcome::Simulated
            } else {
                match fs::remove_dir_all(&artifact.path) {
                    Ok(()) => Outcome::Deleted,
                    Err(err) => Outcome::Failed(err.to_string()),
                }
            };
            CleanResult {
                path: artifact.path.clone(),
                project: artifact.project_name.clone(),
                ecosystem: artifact.ecosystem.to_string(),
                toolchain: artifact.toolchain.clone(),
                kind: artifact.kind.clone(),
                size: artifact.size,
                outcome,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scan::Artifact;
    use std::path::PathBuf;
    use tempfile::TempDir;

    fn artifact(path: PathBuf, size: u64) -> Artifact {
        Artifact {
            path: path.clone(),
            project_root: path.parent().unwrap().to_path_buf(),
            project_name: "projet".into(),
            ecosystem: "Rust / Maven",
            toolchain: "cargo".into(),
            kind: "target".into(),
            size,
            protected: false,
        }
    }

    #[test]
    fn dry_run_ne_touche_rien() {
        let tmp = TempDir::new().unwrap();
        let target = tmp.path().join("target");
        std::fs::create_dir_all(target.join("debug")).unwrap();
        std::fs::write(target.join("debug").join("app"), "x").unwrap();

        let results = clean_items(&[artifact(target.clone(), 12)], true, |_, _, _| {});
        assert_eq!(results[0].outcome, Outcome::Simulated);
        assert!(target.join("debug").join("app").exists(), "le dry-run ne doit rien supprimer");
    }

    #[test]
    fn suppression_reelle() {
        let tmp = TempDir::new().unwrap();
        let target = tmp.path().join("target");
        std::fs::create_dir_all(&target).unwrap();
        std::fs::write(target.join("app"), "x").unwrap();

        let results = clean_items(&[artifact(target.clone(), 12)], false, |_, _, _| {});
        assert_eq!(results[0].outcome, Outcome::Deleted);
        assert!(!target.exists());
    }

    #[test]
    fn echec_sur_chemin_manquant() {
        let tmp = TempDir::new().unwrap();
        let results = clean_items(&[artifact(tmp.path().join("fantome"), 5)], false, |_, _, _| {});
        assert!(matches!(results[0].outcome, Outcome::Failed(_)));
    }
}
