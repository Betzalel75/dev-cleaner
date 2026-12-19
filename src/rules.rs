//! Règles de détection : répertoires artefacts, marqueurs de projet et
//! identification du gestionnaire de paquets (« détection intelligente »).

use std::path::Path;

/// Profondeur maximale d'exploration sous chaque racine.
pub const MAX_DEPTH: usize = 12;

/// Répertoires jamais explorés pendant l'analyse.
pub const SKIP_DIRS: &[&str] = &[".git", ".venv", "venv", "env", ".tox", ".idea", ".vscode"];

/// Une règle d'artefact.
pub struct Rule {
    /// Nom du répertoire artefact, relatif au projet (ex. "node_modules",
    /// ".angular/cache" pour un artefact imbriqué).
    pub dir: &'static str,
    /// Écosystème affiché pour l'artefact.
    pub ecosystem: &'static str,
    /// Fichiers dont l'un doit exister dans le projet parent.
    /// Une liste vide signifie « détecté partout ».
    pub markers: &'static [&'static str],
    /// Initiales affichées dans le badge coloré de l'interface.
    pub badge: &'static str,
    /// Couleur RVB du badge.
    pub color: (u8, u8, u8),
}

/// Toutes les règles connues (reprises de la version Python, badges ajoutés
/// pour l'interface graphique).
pub const RULES: &[Rule] = &[
    Rule { dir: "target", ecosystem: "Rust / Maven", markers: &["Cargo.toml", "pom.xml"], badge: "RS", color: (234, 88, 14) },
    Rule { dir: "node_modules", ecosystem: "Node.js", markers: &["package.json"], badge: "JS", color: (22, 163, 74) },
    Rule { dir: ".next", ecosystem: "Next.js", markers: &["package.json"], badge: "NW", color: (30, 41, 59) },
    Rule { dir: ".nuxt", ecosystem: "Nuxt", markers: &["package.json"], badge: "NU", color: (5, 150, 105) },
    Rule { dir: ".svelte-kit", ecosystem: "SvelteKit", markers: &["package.json"], badge: "SV", color: (230, 41, 30) },
    Rule { dir: ".angular/cache", ecosystem: "Angular (cache)", markers: &["angular.json"], badge: "NG", color: (220, 38, 38) },
    Rule { dir: "__pycache__", ecosystem: "Python (bytecode)", markers: &[], badge: "PY", color: (37, 99, 235) },
    Rule { dir: ".pytest_cache", ecosystem: "pytest", markers: &[], badge: "PY", color: (37, 99, 235) },
    Rule { dir: ".mypy_cache", ecosystem: "mypy", markers: &[], badge: "PY", color: (37, 99, 235) },
    Rule { dir: ".ruff_cache", ecosystem: "Ruff", markers: &[], badge: "PY", color: (37, 99, 235) },
    Rule { dir: ".gradle", ecosystem: "Gradle (cache projet)", markers: &["settings.gradle", "settings.gradle.kts", "build.gradle", "build.gradle.kts"], badge: "JV", color: (2, 132, 199) },
    Rule { dir: "build", ecosystem: "Build (Gradle/CMake)", markers: &["build.gradle", "build.gradle.kts", "CMakeLists.txt"], badge: "BL", color: (124, 58, 237) },
    Rule { dir: "cmake-build-debug", ecosystem: "CMake", markers: &["CMakeLists.txt"], badge: "CM", color: (71, 85, 105) },
    Rule { dir: "cmake-build-release", ecosystem: "CMake", markers: &["CMakeLists.txt"], badge: "CM", color: (71, 85, 105) },
];

/// Le nom donné est-il le composant d'entrée d'une règle d'artefact ?
/// Sert à ne pas explorer l'intérieur des artefacts déjà trouvés
/// (ex. "node_modules" ou ".angular", parent de ".angular/cache").
pub fn is_artifact_component(name: &str) -> bool {
    RULES.iter().any(|r| {
        r.dir == name
            || r
                .dir
                .split_once('/')
                .is_some_and(|(parent, _)| parent == name)
    })
}

/// Vérifie la présence d'un marqueur dans le répertoire projet.
/// Une liste vide de marqueurs valide toujours.
pub fn has_marker(project: &Path, markers: &[&str]) -> bool {
    markers.is_empty() || markers.iter().any(|m| project.join(m).exists())
}

/// Identifie le gestionnaire de paquets / outil de build d'un projet à partir
/// de ses fichiers de verrouillage puis de ses manifestes.
///
/// Les verrous spécifiques sont examinés avant les manifestes génériques :
/// un projet contenant à la fois `package.json` et `pnpm-lock.yaml` est
/// signalé comme projet pnpm, pas npm.
pub fn detect_toolchain(project: &Path) -> String {
    let has = |name: &str| project.join(name).exists();

    if has("pnpm-lock.yaml") {
        return "pnpm".into();
    }
    if has("yarn.lock") {
        return "yarn".into();
    }
    if has("bun.lockb") || has("bun.lock") {
        return "bun".into();
    }
    if has("package-lock.json") {
        return "npm".into();
    }
    if has("Cargo.toml") {
        return "cargo".into();
    }
    if has("go.mod") {
        return "go".into();
    }
    if has("pom.xml") {
        return "maven".into();
    }
    if has("build.gradle")
        || has("build.gradle.kts")
        || has("settings.gradle")
        || has("settings.gradle.kts")
    {
        return "gradle".into();
    }
    if has("CMakeLists.txt") {
        return "cmake".into();
    }
    if has("angular.json") {
        return "angular cli".into();
    }
    if has("poetry.lock") {
        return "poetry".into();
    }
    if has("uv.lock") {
        return "uv".into();
    }
    if has("Pipfile") || has("Pipfile.lock") {
        return "pipenv".into();
    }
    if has("pyproject.toml") || has("setup.py") || has("setup.cfg") || has("requirements.txt") {
        return "pip".into();
    }
    if has("composer.json") {
        return "composer".into();
    }
    if has("Gemfile") {
        return "bundler".into();
    }
    if has("package.json") {
        return "npm".into();
    }
    if has("Makefile") {
        return "make".into();
    }
    "—".into()
}

/// Badge et couleur associés à un type d'artefact.
pub fn badge_for(kind: &str) -> (&'static str, (u8, u8, u8)) {
    RULES
        .iter()
        .find(|r| r.dir == kind)
        .map(|r| (r.badge, r.color))
        .unwrap_or(("?", (148, 163, 184)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn composants_artefacts() {
        assert!(is_artifact_component("node_modules"));
        assert!(is_artifact_component("target"));
        assert!(is_artifact_component(".angular")); // parent de ".angular/cache"
        assert!(!is_artifact_component("src"));
        assert!(!is_artifact_component("angular.json"));
    }

    #[test]
    fn marqueurs_vides_toujours_valides() {
        let dir = TempDir::new().unwrap();
        assert!(has_marker(dir.path(), &[]));
        assert!(!has_marker(dir.path(), &["Cargo.toml"]));
    }

    #[test]
    fn outil_selon_le_verrou() {
        let dir = TempDir::new().unwrap();
        let p = dir.path();
        for f in ["package.json", "pnpm-lock.yaml"] {
            fs::write(p.join(f), "{}").unwrap();
        }
        assert_eq!(detect_toolchain(p), "pnpm");

        let dir = TempDir::new().unwrap();
        let p = dir.path();
        for f in ["package.json", "yarn.lock"] {
            fs::write(p.join(f), "{}").unwrap();
        }
        assert_eq!(detect_toolchain(p), "yarn");

        let dir = TempDir::new().unwrap();
        let p = dir.path();
        for f in ["package.json", "package-lock.json"] {
            fs::write(p.join(f), "{}").unwrap();
        }
        assert_eq!(detect_toolchain(p), "npm");

        let dir = TempDir::new().unwrap();
        let p = dir.path();
        fs::write(p.join("package.json"), "{}").unwrap();
        assert_eq!(detect_toolchain(p), "npm");

        let dir = TempDir::new().unwrap();
        let p = dir.path();
        fs::write(p.join("Cargo.toml"), "[package]").unwrap();
        assert_eq!(detect_toolchain(p), "cargo");

        let dir = TempDir::new().unwrap();
        let p = dir.path();
        for f in ["pyproject.toml", "uv.lock"] {
            fs::write(p.join(f), "").unwrap();
        }
        assert_eq!(detect_toolchain(p), "uv");

        let dir = TempDir::new().unwrap();
        let p = dir.path();
        fs::write(p.join("CMakeLists.txt"), "").unwrap();
        assert_eq!(detect_toolchain(p), "cmake");
    }

    #[test]
    fn outil_inconnu() {
        let dir = TempDir::new().unwrap();
        assert_eq!(detect_toolchain(dir.path()), "—");
    }

    #[test]
    fn badge_associe_au_type() {
        let (badge, color) = badge_for("node_modules");
        assert_eq!(badge, "JS");
        assert_eq!(color, (22, 163, 74));
        assert_eq!(badge_for("inconnu").0, "?");
    }
}
