//! Outils annexes : nettoyage global Docker et cache de compilation Go.
//!
//! Ces nettoyages sont globaux : ils ne dépendent pas des répertoires
//! configurés. Docker est nettoyé sans `--volumes` (les volumes sont
//! conservés, comme dans la version Python) ; Go perd uniquement son cache
//! de compilation et de tests, jamais ses sources ni ses modules.

use crate::scan;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Résultat d'une commande externe.
pub struct ToolResult {
    /// La commande a abouti (code de retour 0).
    pub ok: bool,
    /// Sortie texte (stdout, puis stderr) à afficher.
    pub output: String,
}

/// Dans le bac à sable Flatpak, les outils de l'hôte (docker, go) ne sont ni
/// installés dans le runtime ni dans le PATH : on passe par `flatpak-spawn
/// --host` (autorisé par `--talk-name=org.freedesktop.Flatpak`).
fn in_flatpak() -> bool {
    Path::new("/.flatpak-info").exists()
}

/// Prépare une commande, exécutée sur l'hôte si l'application tourne en Flatpak.
fn command(program: &str, args: &[&str]) -> Command {
    if in_flatpak() {
        let mut cmd = Command::new("flatpak-spawn");
        cmd.arg("--host").arg(program).args(args);
        cmd
    } else {
        let mut cmd = Command::new(program);
        cmd.args(args);
        cmd
    }
}

/// Indique si une commande est trouvable et exécutable dans le PATH.
pub fn have_command(name: &str) -> bool {
    if in_flatpak() {
        return command(
            "sh",
            &["-c", "command -v \"$1\" >/dev/null 2>&1", "sh", name],
        )
        .status()
        .map(|status| status.success())
        .unwrap_or(false);
    }
    let Some(path_var) = std::env::var_os("PATH") else {
        return false;
    };
    std::env::split_paths(&path_var).any(|dir| {
        #[cfg(unix)]
        {
            is_executable(&dir.join(name))
        }
        #[cfg(windows)]
        {
            [".exe", ".cmd", ".bat"]
                .iter()
                .any(|ext| dir.join(format!("{name}{ext}")).is_file())
        }
    })
}

#[cfg(unix)]
fn is_executable(path: &std::path::Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    match path.metadata() {
        Ok(metadata) => metadata.is_file() && metadata.permissions().mode() & 0o111 != 0,
        Err(_) => false,
    }
}

/// Exécute une commande et capture sa sortie.
fn run(program: &str, args: &[&str]) -> ToolResult {
    match command(program, args).output() {
        Ok(out) => {
            let mut text = String::from_utf8_lossy(&out.stdout).trim().to_string();
            let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
            if !err.is_empty() {
                if !text.is_empty() {
                    text.push('\n');
                }
                text.push_str(&err);
            }
            ToolResult { ok: out.status.success(), output: text }
        }
        Err(err) => ToolResult {
            ok: false,
            output: format!("Impossible d'exécuter « {program} » : {err}"),
        },
    }
}

/// `docker system df` : utilisation disque de Docker.
pub fn docker_df() -> ToolResult {
    run("docker", &["system", "df"])
}

/// `docker system prune -f` : nettoye les conteneurs arrêtés, réseaux et
/// images en suspens. Les volumes sont conservés (pas de `--volumes`).
pub fn docker_prune() -> ToolResult {
    run("docker", &["system", "prune", "-f"])
}

/// Emplacement du cache de compilation Go (`go env GOCACHE`).
pub fn go_cache_dir() -> Option<PathBuf> {
    if let Ok(out) = command("go", &["env", "GOCACHE"]).output() {
        if out.status.success() {
            let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !text.is_empty() {
                return Some(PathBuf::from(text));
            }
        }
    }
    // Repli : emplacements par défaut.
    if let Some(home) = std::env::var_os("HOME") {
        return Some(PathBuf::from(home).join(".cache").join("go-build"));
    }
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        return Some(PathBuf::from(local).join("go-build"));
    }
    None
}

/// Taille du cache de compilation Go, en octets.
pub fn go_cache_size() -> u64 {
    go_cache_dir().map(|dir| scan::directory_size(&dir)).unwrap_or(0)
}

/// `go clean -cache -testcache` : vide le cache de compilation global.
/// Les sources et le cache des modules ne sont pas touchés.
pub fn go_clean_cache() -> ToolResult {
    run("go", &["clean", "-cache", "-testcache"])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detection_de_commandes() {
        // Sur ce système, `sh` existe toujours, `dev-cleaner-cmd-fantome` jamais.
        assert!(have_command("sh"));
        assert!(!have_command("dev-cleaner-cmd-fantome"));
    }

    #[test]
    fn commande_introuvable_erreur_propre() {
        let result = run("dev-cleaner-cmd-fantome", &["--version"]);
        assert!(!result.ok);
        assert!(result.output.contains("Impossible d'exécuter"));
    }
}
