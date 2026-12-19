//! Analyse des répertoires racines : détection des artefacts et calcul
//! des tailles.
//!
//! La marche suit la sémantique de la version Python : exploration en
//! profondeur, profondeur maximale [`MAX_DEPTH`], liens symboliques ignorés,
//! répertoires exclus jamais explorés, et intérieur des artefacts jamais
//! exploré (un projet dans un `node_modules` n'est pas un projet).

use crate::config::{normalize, Exclusions};
use crate::rules;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

/// Un artefact candidat au nettoyage.
#[derive(Debug, Clone)]
pub struct Artifact {
    /// Chemin absolu du répertoire artefact.
    pub path: PathBuf,
    /// Projet contenant l'artefact.
    pub project_root: PathBuf,
    /// Nom du projet (dernier composant du chemin du projet).
    pub project_name: String,
    /// Écosystème déclaré par la règle.
    pub ecosystem: &'static str,
    /// Gestionnaire de paquets / outil de build identifié.
    pub toolchain: String,
    /// Nom du répertoire artefact (ex. "node_modules").
    pub kind: String,
    /// Taille totale en octets.
    pub size: u64,
    /// Protégé par une exclusion utilisateur.
    pub protected: bool,
}

/// Statistiques d'analyse.
#[derive(Debug, Default)]
pub struct ScanStats {
    /// Nombre de répertoires visités.
    pub visited: u64,
}

/// Marqueurs servant à identifier la racine d'un projet (pour l'affichage
/// et la détection du gestionnaire de paquets, même quand l'artefact se
/// trouve dans un sous-répertoire du projet).
const PROJECT_MARKERS: &[&str] = &[
    "Cargo.toml", "package.json", "pom.xml", "build.gradle", "build.gradle.kts",
    "settings.gradle", "settings.gradle.kts", "CMakeLists.txt", "pyproject.toml",
    "setup.py", "setup.cfg", "go.mod", "composer.json", "Gemfile", "Makefile",
    "angular.json", "requirements.txt",
];

/// Cherche la racine du projet contenant le répertoire parent d'un artefact :
/// remonte les parents jusqu'à la racine d'analyse en cherchant un marqueur
/// de projet (le plus profond gagne). Sans marqueur, le parent immédiat.
fn find_project_root(artifact_parent: &Path, base: &Path) -> PathBuf {
    let mut current = artifact_parent;
    while current.starts_with(base) {
        if PROJECT_MARKERS.iter().any(|m| current.join(m).exists()) {
            return current.to_path_buf();
        }
        match current.parent() {
            Some(parent) if parent.starts_with(base) => current = parent,
            _ => break,
        }
    }
    artifact_parent.to_path_buf()
}

/// Analyse les racines et appelle `on_found` pour chaque artefact découvert
/// (ordre de découverte), puis `on_progress` périodiquement.
///
/// Retourne les statistiques de l'analyse ; les artefacts sont livrés au fil
/// de l'eau pour garder l'interface réactive.
pub fn scan_roots(
    roots: &[PathBuf],
    exclusions: &Exclusions,
    mut on_found: impl FnMut(Artifact),
    mut on_progress: impl FnMut(u64, &Path),
) -> ScanStats {
    let mut stats = ScanStats::default();
    let mut seen: HashSet<PathBuf> = HashSet::new();

    for base in roots {
        let base = normalize(&fs::canonicalize(base).unwrap_or_else(|_| base.clone()));
        let mut stack: Vec<PathBuf> = vec![base.clone()];
        while let Some(dir) = stack.pop() {
            stats.visited += 1;
            if stats.visited % 64 == 0 {
                on_progress(stats.visited, &dir);
            }

            // Candidats à ce niveau : un candidat doit se trouver dans un
            // projet reconnaissable (marqueurs dans le répertoire parent).
            for rule in rules::RULES {
                let candidate = dir.join(rule.dir);
                if !is_real_dir(&candidate)
                    || !rules::has_marker(&dir, rule.markers)
                {
                    continue;
                }
                let path = normalize(&candidate);
                if !seen.insert(path.clone()) {
                    continue;
                }
                on_progress(stats.visited, &candidate);
                // Détection intelligente : remonte à la racine du projet
                // (un __pycache__ peut se trouver dans un sous-paquet).
                let project_root = find_project_root(&dir, &base);
                let artifact = Artifact {
                    path: path.clone(),
                    project_name: project_root
                        .file_name()
                        .map(|s| s.to_string_lossy().into_owned())
                        .unwrap_or_default(),
                    ecosystem: rule.ecosystem,
                    toolchain: rules::detect_toolchain(&project_root),
                    kind: rule.dir.to_string(),
                    size: directory_size(&candidate),
                    protected: exclusions.is_protected(&candidate, &project_root),
                    project_root,
                };
                on_found(artifact);
            }

            // Descente : profondeur limitée, répertoires exclus et artefacts
            // ignorés, liens symboliques jamais suivis.
            let depth = dir
                .strip_prefix(&base)
                .map(|rel| rel.components().count())
                .unwrap_or(0);
            if depth >= rules::MAX_DEPTH {
                continue;
            }
            if let Ok(entries) = fs::read_dir(&dir) {
                for entry in entries.flatten() {
                    let Ok(file_type) = entry.file_type() else {
                        continue;
                    };
                    if file_type.is_symlink() || !file_type.is_dir() {
                        continue;
                    }
                    let name = entry.file_name();
                    let name = name.to_string_lossy();
                    if rules::SKIP_DIRS.iter().any(|s| name == *s) {
                        continue;
                    }
                    if rules::is_artifact_component(&name) {
                        continue;
                    }
                    stack.push(entry.path());
                }
            }
        }
    }
    stats
}

/// Taille totale d'un répertoire, sans suivre les liens symboliques.
///
/// Les erreurs (permissions, répertoires disparus) sont ignorées : la taille
/// reste une estimation honnête de ce qui peut être récupéré.
pub fn directory_size(path: &Path) -> u64 {
    let mut total: u64 = 0;
    let mut stack = vec![path.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            if file_type.is_symlink() {
                continue;
            }
            if file_type.is_dir() {
                stack.push(entry.path());
                continue;
            }
            // Systèmes de fichiers sans type d'entrée : classement par métadonnées.
            if let Ok(metadata) = entry.metadata() {
                if metadata.is_dir() {
                    stack.push(entry.path());
                } else {
                    total += metadata.len();
                }
            }
        }
    }
    total
}

/// Répertoire réel (pas un lien symbolique) ?
fn is_real_dir(path: &Path) -> bool {
    fs::symlink_metadata(path)
        .map(|metadata| metadata.is_dir())
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    fn touch(path: &Path, bytes: u64) {
        fs::write(path, vec![0u8; bytes as usize]).unwrap();
    }
    #[test]
    fn detecte_les_ecosystemes_connus() {
        let tmp = TempDir::new().unwrap();
        let base = tmp.path();

        // Rust : Cargo.toml + target/
        let p = base.join("projet-rs");
        fs::create_dir_all(p.join("src")).unwrap();
        touch(&p.join("Cargo.toml"), 10);
        touch(&p.join("src").join("main.rs"), 5);
        fs::create_dir_all(p.join("target").join("debug")).unwrap();
        touch(&p.join("target").join("debug").join("app"), 500);

        // Node.js avec pnpm
        let p = base.join("projet-js");
        fs::create_dir_all(p.join("src")).unwrap();
        touch(&p.join("package.json"), 10);
        touch(&p.join("pnpm-lock.yaml"), 10);
        fs::create_dir_all(p.join("node_modules").join("react")).unwrap();
        touch(&p.join("node_modules").join("react").join("index.js"), 300);

        // Python sans marqueur (règles à marqueurs vides)
        let p = base.join("projet-py");
        fs::create_dir_all(p.join("pkg")).unwrap();
        touch(&p.join("pyproject.toml"), 10);
        fs::create_dir_all(p.join("pkg").join("__pycache__")).unwrap();
        touch(&p.join("pkg").join("__pycache__").join("x.pyc"), 100);

        // Un répertoire "build" sans marqueur ne doit PAS être détecté.
        let p = base.join("pas-un-projet");
        fs::create_dir_all(p.join("build")).unwrap();
        touch(&p.join("build").join("binaire"), 700);

        let excl = Exclusions::new(&[]);
        let mut found = Vec::new();
        let stats = scan_roots(
            &[base.to_path_buf()],
            &excl,
            |artifact| found.push(artifact),
            |_, _| {},
        );

        let mut summary: Vec<(String, String)> = found
            .iter()
            .map(|a| (a.kind.clone(), a.toolchain.clone()))
            .collect();
        summary.sort();

        assert!(
            summary.contains(&("target".into(), "cargo".into())),
            "target Rust non détecté : {summary:?}"
        );
        assert!(
            summary.contains(&("node_modules".into(), "pnpm".into())),
            "node_modules pnpm non détecté : {summary:?}"
        );
        assert!(
            summary.contains(&("__pycache__".into(), "pip".into())),
            "__pycache__ non détecté : {summary:?}"
        );
        assert!(
            !found.iter().any(|a| a.kind == "build"),
            "build sans marqueur ne doit pas être détecté"
        );
        assert!(stats.visited >= 3);
    }

    #[test]
    fn ne_descend_pas_dans_les_artefacts() {
        let tmp = TempDir::new().unwrap();
        let base = tmp.path();

        // Projet JS avec un projet imbriqué DANS node_modules :
        // ce projet imbriqué ne doit pas être détecté.
        let nested = base
            .join("projet-js")
            .join("node_modules")
            .join("nested-proj");
        fs::create_dir_all(nested.join("target").join("debug")).unwrap();
        touch(&nested.join("Cargo.toml"), 10);
        touch(&nested.join("target").join("debug").join("app"), 999);
        touch(&base.join("projet-js").join("package.json"), 10);

        let mut found = Vec::new();
        scan_roots(&[base.to_path_buf()], &Exclusions::new(&[]), |a| {
            found.push(a)
        }, |_, _| {});

        assert_eq!(found.len(), 1, "seul node_modules doit être détecté : {found:?}");
        assert_eq!(found[0].kind, "node_modules");
    }

    #[test]
    fn ignore_liens_symboliques_et_repertoires_exclus() {
        let tmp = TempDir::new().unwrap();
        let base = tmp.path();

        // .git est exclu : le target qu'il contient ne doit pas être trouvé.
        let inside_git = base.join("repo").join(".git").join("target");
        fs::create_dir_all(&inside_git).unwrap();
        touch(&base.join("repo").join("Cargo.toml"), 10);
        touch(&inside_git.join("app"), 400);

        // Lien symbolique vers un projet : ignoré.
        let outside = base.join("exterieur");
        fs::create_dir_all(outside.join("target")).unwrap();
        touch(&outside.join("Cargo.toml"), 10);
        touch(&outside.join("target").join("app"), 400);
        #[cfg(unix)]
        std::os::unix::fs::symlink(&outside, base.join("repo").join("lien")).unwrap();

        // Lien symbolique comme artefact lui-même : ignoré.
        let real_artifact = base.join("vrai-target");
        fs::create_dir_all(&real_artifact).unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(&real_artifact, base.join("repo").join("target")).unwrap();

        let mut found = Vec::new();
        scan_roots(&[base.join("repo")], &Exclusions::new(&[]), |a| {
            found.push(a)
        }, |_, _| {});

        assert!(found.is_empty(), "rien ne doit être détecté : {found:?}");
    }

    #[test]
    fn respecte_la_profondeur_maximale() {
        let tmp = TempDir::new().unwrap();
        let base = tmp.path();
        // Chaîne de répertoires plus profonde que MAX_DEPTH.
        let mut deep = base.to_path_buf();
        for i in 0..(rules::MAX_DEPTH + 2) {
            deep = deep.join(format!("d{i}"));
        }
        fs::create_dir_all(deep.join("__pycache__")).unwrap();
        touch(&deep.join("__pycache__").join("x.pyc"), 10);

        let mut found = Vec::new();
        scan_roots(&[base.to_path_buf()], &Exclusions::new(&[]), |a| {
            found.push(a)
        }, |_, _| {});
        assert!(found.is_empty(), "au-delà de la profondeur maximale : {found:?}");
    }

    #[test]
    fn artefacts_proteges_par_exclusion() {
        let tmp = TempDir::new().unwrap();
        let base = tmp.path();
        let p = base.join("client-prod");
        fs::create_dir_all(p.join("node_modules").join("x")).unwrap();
        touch(&p.join("package.json"), 10);
        touch(&p.join("node_modules").join("x").join("f"), 100);

        let excl = Exclusions::new(&["*-prod".into()]);
        let mut found = Vec::new();
        scan_roots(&[base.to_path_buf()], &excl, |a| found.push(a), |_, _| {});
        assert_eq!(found.len(), 1);
        assert!(found[0].protected);
    }

    #[test]
    fn taille_d_un_repertoire() {
        let tmp = TempDir::new().unwrap();
        let dir = tmp.path().join("gros");
        fs::create_dir_all(dir.join("a").join("b")).unwrap();
        touch(&dir.join("f1"), 100);
        touch(&dir.join("a").join("f2"), 200);
        touch(&dir.join("a").join("b").join("f3"), 300);
        assert_eq!(directory_size(&dir), 600);

        // Un lien symbolique ne compte pas.
        #[cfg(unix)]
        {
            let elsewhere = tmp.path().join("ailleurs");
            fs::create_dir(&elsewhere).unwrap();
            touch(&elsewhere.join("gros"), 5000);
            std::os::unix::fs::symlink(&elsewhere, dir.join("lien")).unwrap();
            std::os::unix::fs::symlink(
                tmp.path().join("ailleurs").join("gros"),
                dir.join("f3-lien"),
            )
            .unwrap();
            assert_eq!(directory_size(&dir), 600);
        }
    }
}
