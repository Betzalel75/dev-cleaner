//! Rapport de nettoyage : espace avant/après et espace réellement récupéré.

use crate::clean::{CleanResult, Outcome};
use crate::scan;

/// Bilan chiffré d'un nettoyage.
pub struct Report {
    /// Taille totale des artefacts trouvés avant le nettoyage (tous
    /// projets confondus, sélectionnés ou non).
    pub before_bytes: u64,
    /// Taille des artefacts restants après le nettoyage.
    pub after_bytes: u64,
    /// Espace réellement récupéré (`before - after`).
    pub recovered_bytes: u64,
    /// Le nettoyage s'est déroulé en mode simulation.
    pub dry_run: bool,
    /// Nombre d'artefacts supprimés.
    pub deleted: usize,
    /// Nombre d'artefacts simulés.
    pub simulated: usize,
    /// Nombre d'échecs.
    pub failed: usize,
    /// Détail par artefact.
    pub items: Vec<CleanResult>,
}

impl Report {
    /// Construit le rapport à partir de la taille globale avant nettoyage
    /// et des résultats détaillés.
    ///
    /// En cas d'échec partiel (suppression interrompue), la taille restante
    /// de l'artefact est re-mesurée sur le disque afin que l'espace
    /// « réellement récupéré » soit honnête. En mode simulation, l'espace
    /// récupéré est l'espace qui aurait été récupéré.
    pub fn build(before_bytes: u64, items: Vec<CleanResult>, dry_run: bool) -> Report {
        let mut recovered: u64 = 0;
        let (mut deleted, mut simulated, mut failed) = (0usize, 0usize, 0usize);
        for item in &items {
            match &item.outcome {
                Outcome::Deleted => {
                    deleted += 1;
                    recovered += item.size;
                }
                Outcome::Simulated => {
                    simulated += 1;
                    if dry_run {
                        // Indicatif : ce qui serait récupéré.
                        recovered += item.size;
                    }
                }
                Outcome::Failed(_) => {
                    failed += 1;
                    let remaining = if item.path.is_dir() {
                        scan::directory_size(&item.path)
                    } else {
                        0
                    };
                    recovered += item.size.saturating_sub(remaining);
                }
            }
        }
        let after_bytes = before_bytes.saturating_sub(recovered);
        Report {
            before_bytes,
            after_bytes,
            recovered_bytes: recovered,
            dry_run,
            deleted,
            simulated,
            failed,
            items,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clean::Outcome;
    use std::path::PathBuf;
    use tempfile::TempDir;

    fn result(path: PathBuf, size: u64, outcome: Outcome) -> CleanResult {
        CleanResult {
            path,
            project: "p".into(),
            ecosystem: "e".into(),
            toolchain: "t".into(),
            kind: "k".into(),
            size,
            outcome,
        }
    }

    #[test]
    fn arithmetique_avant_apres_recupere() {
        let tmp = TempDir::new().unwrap();
        // 1000 avant, un supprimé (400), un simulé (100), un échec intact (500).
        let failed_dir = tmp.path().join("rate");
        std::fs::create_dir_all(&failed_dir).unwrap();
        std::fs::write(failed_dir.join("reste"), vec![0u8; 500]).unwrap();

        let items = vec![
            result(tmp.path().join("a"), 400, Outcome::Deleted),
            result(tmp.path().join("b"), 100, Outcome::Simulated),
            result(failed_dir, 500, Outcome::Failed("refusé".into())),
        ];
        let report = Report::build(1000, items, false);
        assert_eq!(report.before_bytes, 1000);
        assert_eq!(report.recovered_bytes, 400); // le reste n'a pas bougé
        assert_eq!(report.after_bytes, 600);
        assert_eq!(report.deleted, 1);
        assert_eq!(report.simulated, 1);
        assert_eq!(report.failed, 1);
    }

    #[test]
    fn echec_partiel_re_mesure_sur_le_disque() {
        let tmp = TempDir::new().unwrap();
        // L'artefat « échoué » a en réalité perdu la moitié de son contenu :
        // la re-mesure doit comptabiliser ce qui a été récupéré.
        let partial = tmp.path().join("partiel");
        std::fs::create_dir_all(&partial).unwrap();
        std::fs::write(partial.join("reste"), vec![0u8; 250]).unwrap();

        let items = vec![result(partial, 500, Outcome::Failed("interrompu".into()))];
        let report = Report::build(500, items, false);
        assert_eq!(report.recovered_bytes, 250);
        assert_eq!(report.after_bytes, 250);
    }

    #[test]
    fn simulation_rapporte_ce_qui_serait_recupere() {
        let tmp = TempDir::new().unwrap();
        let items = vec![result(tmp.path().join("a"), 300, Outcome::Simulated)];
        let report = Report::build(300, items, true);
        assert_eq!(report.recovered_bytes, 300);
        assert_eq!(report.after_bytes, 0);
        assert!(report.dry_run);
    }
}
