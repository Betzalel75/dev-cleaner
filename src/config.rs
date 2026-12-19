//! Configuration persistée : répertoires racines, exclusions, préférences.
//!
//! La compatibilité ascendante avec la version Python est assurée : le
//! fichier `paths.conf` (`~/.config/dev-cleaner/paths.conf`) est relu tel
//! quel une racine par ligne, `#` pour un commentaire, `~` accepté.
//! Les exclusions vivent dans `exclusions.conf` et les préférences dans
//! `settings.conf`, dans le même répertoire.

use std::fs;
use std::path::{Component, Path, PathBuf};

/// Racines analysées, exclusions et préférences.
#[derive(Debug, Clone, Default)]
pub struct Config {
    /// Répertoires racines à analyser, résolus en chemins absolus.
    pub roots: Vec<PathBuf>,
    /// Motifs d'exclusion : chemin absolu de projet, ou nom/motif.
    pub exclusions: Vec<String>,
    /// Mode simulation activé par défaut au démarrage.
    pub dry_run_default: bool,
    /// Thème sombre activé.
    pub dark_theme: bool,
    /// Avertissements produits au chargement (racines introuvables…).
    pub warnings: Vec<String>,
}

impl Config {
    /// Charge la configuration depuis le répertoire standard.
    pub fn load() -> Config {
        Config::load_from(&config_dir())
    }

    /// Charge la configuration depuis un répertoire donné (utile aux tests).
    pub fn load_from(dir: &Path) -> Config {
        let mut config = Config::default();
        config.roots = load_roots(&dir.join("paths.conf"), &mut config.warnings);
        config.exclusions = load_lines(&dir.join("exclusions.conf"));
        let settings = load_settings(&dir.join("settings.conf"));
        config.dry_run_default = settings.dry_run_default;
        config.dark_theme = settings.dark_theme;
        config
    }

    /// Écrit les trois fichiers dans le répertoire standard.
    pub fn save(&self) -> std::io::Result<()> {
        self.save_to(&config_dir())
    }

    /// Écrit les trois fichiers dans un répertoire donné (utile aux tests).
    pub fn save_to(&self, dir: &Path) -> std::io::Result<()> {
        fs::create_dir_all(dir)?;

        let mut roots = String::from(
            "# dev-cleaner : un répertoire racine par ligne.\n\
             # Une ligne commençant par # est un commentaire ; ~ est accepté.\n\
             # Exemple :\n# ~/Projects\n",
        );
        for root in &self.roots {
            roots.push_str(&root.to_string_lossy());
            roots.push('\n');
        }
        fs::write(dir.join("paths.conf"), roots)?;

        let mut exclusions = String::from(
            "# dev-cleaner : un motif d'exclusion par ligne.\n\
             # - Chemin absolu (ex. ~/Work/client-a) : protège ce projet et tout ce qu'il contient.\n\
             # - Nom ou motif (ex. *-prod, node_modules) : protège les projets portant ce nom.\n",
        );
        for pattern in &self.exclusions {
            exclusions.push_str(pattern);
            exclusions.push('\n');
        }
        fs::write(dir.join("exclusions.conf"), exclusions)?;

        fs::write(
            dir.join("settings.conf"),
            format!(
                "# dev-cleaner : préférences\n\ndry-run = {}\ntheme = {}\n",
                self.dry_run_default,
                if self.dark_theme { "dark" } else { "light" }
            ),
        )?;
        Ok(())
    }

    /// Ajoute une racine après développement du `~` et vérification d'existence.
    pub fn add_root(&mut self, raw: &str) -> Result<PathBuf, String> {
        let expanded = expand_tilde(raw);
        if !expanded.is_dir() {
            return Err(format!("Répertoire introuvable : {}", expanded.display()));
        }
        let resolved = normalize(&fs::canonicalize(&expanded).unwrap_or(expanded));
        if self.roots.iter().any(|r| r == &resolved) {
            return Err(format!(
                "Répertoire déjà configuré : {}",
                resolved.display()
            ));
        }
        self.roots.push(resolved.clone());
        Ok(resolved)
    }

    pub fn remove_root(&mut self, index: usize) {
        if index < self.roots.len() {
            self.roots.remove(index);
        }
    }

    /// Ajoute un motif d'exclusion (non vide, non dupliqué).
    pub fn add_exclusion(&mut self, pattern: &str) -> Result<String, String> {
        let trimmed = pattern.trim();
        if trimmed.is_empty() {
            return Err("Le motif d'exclusion est vide.".into());
        }
        if self.exclusions.iter().any(|e| e == trimmed) {
            return Err(format!("Motif déjà présent : {trimmed}"));
        }
        self.exclusions.push(trimmed.to_string());
        Ok(trimmed.to_string())
    }

    pub fn remove_exclusion(&mut self, index: usize) {
        if index < self.exclusions.len() {
            self.exclusions.remove(index);
        }
    }
}

/// Exclusions compilées, pour un test rapide pendant l'analyse.
pub struct Exclusions {
    /// Entrées sous forme de chemins absolus normalisés.
    paths: Vec<PathBuf>,
    /// Motifs de nom (avec jokers `*` et `?`).
    patterns: Vec<String>,
}

impl Exclusions {
    /// Compile la liste des motifs. Chaque motif est soit un chemin absolu
    /// (le `~` est développé), soit un motif de nom.
    pub fn new(patterns: &[String]) -> Self {
        let mut paths = Vec::new();
        let mut names = Vec::new();
        for pattern in patterns {
            let trimmed = pattern.trim();
            if trimmed.is_empty() {
                continue;
            }
            let expanded = expand_tilde(trimmed);
            if expanded.is_absolute() {
                paths.push(normalize(&expanded));
            } else {
                names.push(trimmed.to_string());
            }
        }
        Exclusions {
            paths,
            patterns: names,
        }
    }

    /// L'artefact (ou son projet) est-il protégé par une exclusion ?
    pub fn is_protected(&self, artifact: &Path, project_root: &Path) -> bool {
        // Chemins absolus : protègent le projet et tout ce qu'il contient.
        if self
            .paths
            .iter()
            .any(|p| artifact.starts_with(p) || project_root.starts_with(p))
        {
            return true;
        }
        // Motifs de nom : comparés au nom de l'artefact ou du projet.
        let artifact_name = artifact
            .file_name()
            .map(|s| s.to_string_lossy().into_owned());
        let project_name = project_root
            .file_name()
            .map(|s| s.to_string_lossy().into_owned());
        self.patterns.iter().any(|pattern| {
            artifact_name
                .as_deref()
                .is_some_and(|name| glob_match(pattern, name))
                || project_name
                    .as_deref()
                    .is_some_and(|name| glob_match(pattern, name))
        })
    }
}

/// Répertoire personnel de l'utilisateur, sans dépendance externe.
pub fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
}

/// Développe un chemin commençant par `~` ou `~/`.
pub fn expand_tilde(input: &str) -> PathBuf {
    let trimmed = input.trim();
    if trimmed == "~" {
        return home_dir().unwrap_or_else(|| PathBuf::from("~"));
    }
    if let Some(rest) = trimmed.strip_prefix("~/") {
        if let Some(home) = home_dir() {
            return home.join(rest);
        }
    }
    PathBuf::from(trimmed)
}

/// Répertoire de configuration de dev-cleaner (XDG sous Linux).
pub fn config_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("XDG_CONFIG_HOME") {
        if !dir.is_empty() {
            return PathBuf::from(dir).join("dev-cleaner");
        }
    }
    if let Some(home) = home_dir() {
        if cfg!(windows) {
            return home.join("AppData").join("Local").join("dev-cleaner");
        }
        if cfg!(target_os = "macos") {
            return home
                .join("Library")
                .join("Application Support")
                .join("dev-cleaner");
        }
        return home.join(".config").join("dev-cleaner");
    }
    PathBuf::from(".dev-cleaner")
}

/// Normalisation lexicale d'un chemin (résout `.` et `..` sans suivre les
/// liens symboliques).
pub fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::ParentDir => {
                out.pop();
            }
            Component::CurDir => {}
            other => out.push(other.as_os_str()),
        }
    }
    out
}

/// Correspondance de motif type shell : `*` (séquence quelconque),
/// `?` (un caractère). Itératif, avec retour arrière sur l'étoile.
fn glob_match(pattern: &str, text: &str) -> bool {
    let p = pattern.as_bytes();
    let t = text.as_bytes();
    let (mut pi, mut ti) = (0usize, 0usize);
    let (mut star_pi, mut star_ti) = (usize::MAX, 0usize);
    while ti < t.len() {
        if pi < p.len() && (p[pi] == b'?' || p[pi] == t[ti]) {
            pi += 1;
            ti += 1;
        } else if pi < p.len() && p[pi] == b'*' {
            star_pi = pi;
            star_ti = ti;
            pi += 1;
        } else if star_pi != usize::MAX {
            pi = star_pi + 1;
            star_ti += 1;
            ti = star_ti;
        } else {
            return false;
        }
    }
    while pi < p.len() && p[pi] == b'*' {
        pi += 1;
    }
    pi == p.len()
}

/// Lecture d'un fichier « une entrée par ligne » (commentaires `#`, lignes vides).
fn load_lines(file: &Path) -> Vec<String> {
    let Ok(text) = fs::read_to_string(file) else {
        return Vec::new();
    };
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(str::to_string)
        .collect()
}

/// Lecture de `paths.conf` (format d'origine de la version Python).
fn load_roots(file: &Path, warnings: &mut Vec<String>) -> Vec<PathBuf> {
    let Ok(text) = fs::read_to_string(file) else {
        return Vec::new();
    };
    let mut roots = Vec::new();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let path = expand_tilde(line);
        if path.is_dir() {
            let resolved = normalize(&fs::canonicalize(&path).unwrap_or(path));
            if !roots.contains(&resolved) {
                roots.push(resolved);
            }
        } else {
            warnings.push(format!("Chemin ignoré (introuvable) : {}", path.display()));
        }
    }
    roots
}

/// Préférences lues dans `settings.conf` (paires `clé = valeur`).
#[derive(Default)]
struct Settings {
    dry_run_default: bool,
    dark_theme: bool,
}

fn load_settings(file: &Path) -> Settings {
    let mut settings = Settings::default();
    let Ok(text) = fs::read_to_string(file) else {
        return settings;
    };
    for line in text.lines() {
        if let Some((key, value)) = line.trim().split_once('=') {
            match key.trim() {
                "dry-run" => {
                    settings.dry_run_default = matches!(value.trim(), "true" | "1" | "yes" | "oui");
                }
                "theme" => {
                    settings.dark_theme = matches!(value.trim(), "dark" | "sombre");
                }
                _ => {}
            }
        }
    }
    settings
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    fn write(dir: &Path, name: &str, content: &str) {
        fs::write(dir.join(name), content).unwrap();
    }

    #[test]
    fn compatibilite_paths_conf_python() {
        let tmp = TempDir::new().unwrap();
        let projects = tmp.path().join("projets");
        fs::create_dir(&projects).unwrap();
        write(
            tmp.path(),
            "paths.conf",
            &format!(
                "# commentaire\n\n{}\n~/introuvable-peut-importe\n",
                projects.display()
            ),
        );
        let config = Config::load_from(tmp.path());
        assert_eq!(config.roots, vec![fs::canonicalize(&projects).unwrap()]);
        assert_eq!(config.warnings.len(), 1);
        assert!(config.warnings[0].contains("introuvable-peut-importe"));
    }

    #[test]
    fn aller_retour_complet() {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path().join("dev");
        fs::create_dir(&root).unwrap();

        let config = Config {
            roots: vec![root.clone()],
            exclusions: vec!["*-prod".into()],
            dry_run_default: true,
            dark_theme: true,
            warnings: Vec::new(),
        };
        config.save_to(tmp.path()).unwrap();

        let reloaded = Config::load_from(tmp.path());
        assert_eq!(reloaded.roots, vec![fs::canonicalize(&root).unwrap()]);
        assert_eq!(reloaded.exclusions, vec!["*-prod"]);
        assert!(reloaded.dry_run_default);
        assert!(reloaded.dark_theme);
    }

    #[test]
    fn ajout_et_doublons() {
        let tmp = TempDir::new().unwrap();
        let mut config = Config::default();
        let added = config.add_root(&tmp.path().to_string_lossy()).unwrap();
        assert!(added.is_absolute());
        assert!(config.add_root(&tmp.path().to_string_lossy()).is_err());
        assert!(config.add_root("/chemin/qui/nexiste/pas").is_err());
        assert!(config.add_exclusion("  ").is_err());
        assert!(config.add_exclusion("client-a").is_ok());
        assert!(config.add_exclusion("client-a").is_err());
    }

    #[test]
    fn motifs_glob() {
        assert!(glob_match("*", ""));
        assert!(glob_match("*", "nimporte"));
        assert!(glob_match("*-prod", "client-prod"));
        assert!(!glob_match("*-prod", "client-dev"));
        assert!(glob_match("a?c", "abc"));
        assert!(!glob_match("a?c", "abbc"));
        assert!(glob_match("a*c", "abbbc"));
        assert!(glob_match("node_modules", "node_modules"));
        assert!(!glob_match("node_modules", "src"));
    }

    #[test]
    fn protections() {
        let excl = Exclusions::new(&[
            "/home/z/Work/client-a".into(),
            "*-prod".into(),
            "node_modules".into(),
        ]);
        let artifact = Path::new("/home/z/Work/client-a/node_modules");
        let project = Path::new("/home/z/Work/client-a");
        assert!(excl.is_protected(artifact, project));

        // Hors du projet exclu, le motif de nom s'applique.
        let artifact = Path::new("/home/z/Work/autre-prod/target");
        let project = Path::new("/home/z/Work/autre-prod");
        assert!(excl.is_protected(artifact, project));

        // Un simple « node_modules » protège tous les projets JS.
        let artifact = Path::new("/home/z/nimportequoi/node_modules");
        let project = Path::new("/home/z/nimportequoi");
        assert!(excl.is_protected(artifact, project));

        let artifact = Path::new("/home/z/Work/client-b/target");
        let project = Path::new("/home/z/Work/client-b");
        assert!(!excl.is_protected(artifact, project));
    }

    #[test]
    fn developpement_du_tilde() {
        let home = home_dir().unwrap();
        assert!(expand_tilde("~/dev").starts_with(&home));
        assert_eq!(expand_tilde("/absolu"), PathBuf::from("/absolu"));
    }
}
