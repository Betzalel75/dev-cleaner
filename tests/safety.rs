//! Scénarios de sécurité de bout en bout.
//!
//! Vérifient l'exigence n°6 du cahier des charges : les sources, les
//! fichiers de configuration et les fichiers importants ne sont JAMAIS
//! supprimés ni par le dry-run, ni par un nettoyage réel, même sélectif.

use dev_cleaner::clean;
use dev_cleaner::config::Exclusions;
use dev_cleaner::report;
use dev_cleaner::scan;
use std::fs;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

fn touch(path: &Path, bytes: u64) {
    fs::write(path, vec![0u8; bytes as usize]).unwrap();
}

/// Construit un projet complet : marqueurs, sources et artefact.
fn make_project(base: &Path, name: &str, markers: &[&str], artifact: &str, bytes: u64) -> PathBuf {
    let project = base.join(name);
    fs::create_dir_all(project.join("src")).unwrap();
    for marker in markers {
        touch(&project.join(marker), 12);
    }
    // Sources et fichiers importants qui doivent survivre à tout nettoyage.
    touch(&project.join("src").join("main.source"), 5);
    touch(&project.join("README.md"), 20);
    let dir = project.join(artifact).join("interieur");
    fs::create_dir_all(&dir).unwrap();
    touch(&dir.join("blob.bin"), bytes);
    project
}

fn by_project<'a>(found: &'a [scan::Artifact], name: &str) -> &'a scan::Artifact {
    found
        .iter()
        .find(|a| a.project_name == name)
        .unwrap_or_else(|| panic!("artefact du projet « {name} » non trouvé"))
}

/// Tout ce qui n'est pas un répertoire d'artefact dans un projet doit exister.
fn assert_project_intact(project: &Path) {
    let artifact_names = ["target", "node_modules", "__pycache__"];
    for entry in fs::read_dir(project).unwrap().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if artifact_names.contains(&name.as_str()) {
            continue; // artefact : sa suppression est le but du jeu
        }
        assert!(
            entry.path().exists(),
            "fichier important supprimé dans {} : {name}",
            project.display()
        );
    }
}

#[test]
fn le_nettoyage_ne_supprime_jamais_les_sources() {
    let tmp = TempDir::new().unwrap();
    let base = tmp.path().join("Projets");
    fs::create_dir_all(&base).unwrap();

    // Un projet par écosystème + un projet destiné à être protégé.
    let projet_rs = make_project(&base, "projet-rs", &["Cargo.toml"], "target", 400);
    let projet_js = make_project(&base, "projet-js", &["package.json", "pnpm-lock.yaml"], "node_modules", 800);
    let projet_py = make_project(&base, "projet-py", &["pyproject.toml"], "__pycache__", 200);
    let projet_protege = make_project(&base, "client-prod", &["package.json"], "node_modules", 600);

    // Un artefact au sein d'un .git : le répertoire n'est jamais exploré.
    let inside_git = base.join("repo-git").join(".git").join("target");
    fs::create_dir_all(&inside_git).unwrap();
    touch(&base.join("repo-git").join("Cargo.toml"), 12);
    touch(&inside_git.join("app"), 300);

    // Exclusion par motif de nom : tous les projets *-prod sont protégés.
    let exclusions = Exclusions::new(&["*-prod".into()]);

    // ---- analyse ----
    let mut found = Vec::new();
    scan::scan_roots(&[base.clone()], &exclusions, |a| found.push(a), |_, _| {});
    found.sort_by(|a, b| b.size.cmp(&a.size));
    assert_eq!(found.len(), 4, "rs + js + py + protégé : {found:?}");

    // Détection intelligente : écosystèmes et gestionnaires de paquets.
    let rs = by_project(&found, "projet-rs");
    assert_eq!(rs.kind, "target");
    assert_eq!(rs.ecosystem, "Rust / Maven");
    assert_eq!(rs.toolchain, "cargo");

    let js = by_project(&found, "projet-js");
    assert_eq!(js.kind, "node_modules");
    assert_eq!(js.ecosystem, "Node.js");
    assert_eq!(js.toolchain, "pnpm");

    let py = by_project(&found, "projet-py");
    assert_eq!(py.kind, "__pycache__");
    assert_eq!(py.toolchain, "pip");

    // Le projet exclu est détecté mais protégé.
    let locked = by_project(&found, "client-prod");
    assert!(locked.protected);

    // Le contenu de .git n'a jamais été détecté.
    assert!(
        found
            .iter()
            .all(|a| !a.path.starts_with(base.join("repo-git").join(".git")))
    );

    // ---- dry-run : rien ne bouge ----
    let before: u64 = found.iter().map(|a| a.size).sum();
    let results = clean::clean_items(&found, true, |_, _, _| {});
    assert!(results.iter().all(|r| r.outcome == clean::Outcome::Simulated));

    let simulation = report::Report::build(before, results, true);
    assert_eq!(simulation.recovered_bytes, before, "la simulation annonce tout");
    assert_eq!(simulation.after_bytes, 0);

    for project in [&projet_rs, &projet_js, &projet_py, &projet_protege] {
        assert_project_intact(project);
    }
    assert!(projet_rs.join("target").join("interieur").join("blob.bin").exists());

    // ---- nettoyage réel, en ignorant les artefacts protégés ----
    let selectable: Vec<scan::Artifact> =
        found.iter().filter(|a| !a.protected).cloned().collect();
    assert_eq!(selectable.len(), 3);

    let results = clean::clean_items(&selectable, false, |_, _, _| {});
    let bilan = report::Report::build(before, results, false);
    assert_eq!(bilan.recovered_bytes, 400 + 800 + 200);
    assert_eq!(bilan.after_bytes, 600, "seul le projet protégé reste");
    assert_eq!(bilan.deleted, 3);
    assert_eq!(bilan.failed, 0);

    // Les artefacts ciblés ont disparu…
    assert!(!projet_rs.join("target").exists());
    assert!(!projet_js.join("node_modules").exists());
    assert!(!projet_py.join("__pycache__").exists());
    // …mais PAS l'artefact du projet protégé.
    assert!(projet_protege.join("node_modules").join("interieur").join("blob.bin").exists());

    // ---- SÉCURITÉ : sources, configurations et fichiers importants intacts ----
    for project in [&projet_rs, &projet_js, &projet_py, &projet_protege] {
        assert_project_intact(project);
        assert!(project.join("src").join("main.source").exists());
        assert!(project.join("README.md").exists());
    }
    assert!(projet_rs.join("Cargo.toml").exists());
    assert!(projet_js.join("package.json").exists());
    assert!(projet_js.join("pnpm-lock.yaml").exists());
    assert!(projet_py.join("pyproject.toml").exists());
    assert!(projet_protege.join("package.json").exists());

    // Le projet dans .git n'a jamais été touché.
    assert!(inside_git.join("app").exists());
    assert!(base.join("repo-git").join("Cargo.toml").exists());
}

#[test]
fn nettoyage_selectif_ne_supprime_que_les_selectionnes() {
    let tmp = TempDir::new().unwrap();
    let base = tmp.path().join("projets");
    fs::create_dir_all(&base).unwrap();
    let alpha = make_project(&base, "alpha", &["Cargo.toml"], "target", 100);
    let beta = make_project(&base, "beta", &["Cargo.toml"], "target", 100);

    let mut found = Vec::new();
    scan::scan_roots(&[base], &Exclusions::new(&[]), |a| found.push(a), |_, _| {});
    assert_eq!(found.len(), 2);

    // Ne cible que le projet « alpha ».
    let only_alpha: Vec<scan::Artifact> = found
        .iter()
        .filter(|a| a.project_name == "alpha")
        .cloned()
        .collect();
    assert_eq!(only_alpha.len(), 1);

    clean::clean_items(&only_alpha, false, |_, _, _| {});

    assert!(!alpha.join("target").exists(), "alpha devait être nettoyé");
    assert!(beta.join("target").exists(), "beta ne devait pas être nettoyé");
    assert!(alpha.join("Cargo.toml").exists());
    assert!(beta.join("Cargo.toml").exists());
    assert!(beta.join("target").join("interieur").join("blob.bin").exists());
}
