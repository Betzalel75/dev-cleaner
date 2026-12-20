//! Colle entre l'interface Slint et la logique métier (crate `dev_cleaner`).
//!
//! L'interface ne gèle jamais : l'analyse, le nettoyage et les commandes
//! externes tournent dans des threads dédiés qui communiquent avec le fil
//! d'événements via un canal, dépouillé par une minuterie de 80 ms.
//! L'état applicatif n'est manipulé que dans le fil d'événements.

use crate::{AppWindow, ArtifactItem, ExclusionEntry, Palette, ReportItem, RootEntry, Theme};
use dev_cleaner::sizefmt::human_size;
use dev_cleaner::{clean, config, report, rules, scan, tools};
use slint::private_unstable_api::re_exports::ColorScheme;
use slint::{ComponentHandle, Model, ModelRc, VecModel};
use std::cell::RefCell;
use std::collections::HashSet;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::mpsc::{channel, Sender};
use std::time::Duration;

/// Messages envoyés par les threads de travail vers l'interface.
enum Msg {
    ScanFound(scan::Artifact),
    ScanProgress {
        visited: u64,
        current: PathBuf,
    },
    ScanDone {
        visited: u64,
    },
    CleanProgress {
        done: usize,
        total: usize,
    },
    CleanDone {
        before: u64,
        results: Vec<clean::CleanResult>,
    },
    DockerDf(tools::ToolResult),
    DockerPrune(tools::ToolResult),
    GoSize(u64),
    GoClean(tools::ToolResult),
}

/// Modèles Slint partagés, créés une seule fois puis mutés en place.
#[derive(Clone)]
struct Models {
    artifacts: Rc<VecModel<ArtifactItem>>,
    confirm: Rc<VecModel<ReportItem>>,
    report: Rc<VecModel<ReportItem>>,
    roots: Rc<VecModel<RootEntry>>,
    exclusions: Rc<VecModel<ExclusionEntry>>,
}

/// État applicatif, manipulé uniquement dans le fil d'événements.
struct UiState {
    /// Artefacts du dernier scan, triés par taille décroissante.
    /// L'ordre correspond exactement aux lignes du modèle `artifacts`.
    artifacts: Vec<scan::Artifact>,
    /// Chemins des artefacts sélectionnés.
    selected: HashSet<PathBuf>,
    config: config::Config,
    /// Phase de la barre de progression en dents de scie (analyse).
    sawtooth: f32,
}

pub fn run() -> Result<(), slint::PlatformError> {
    let app = AppWindow::new()?;
    // Associe la fenêtre au fichier .desktop pour l'icône et la barre des tâches
    // (notamment sous Wayland, où l'icône de fenêtre n'est pas transmise).
    let _ = slint::set_xdg_app_id("io.github.betzalel75.DevCleaner");
    let (tx, rx) = channel::<Msg>();

    let models = Models {
        artifacts: Rc::new(VecModel::default()),
        confirm: Rc::new(VecModel::default()),
        report: Rc::new(VecModel::default()),
        roots: Rc::new(VecModel::default()),
        exclusions: Rc::new(VecModel::default()),
    };
    app.set_artifacts(ModelRc::from(models.artifacts.clone()));
    app.set_confirm_items(ModelRc::from(models.confirm.clone()));
    app.set_report_items(ModelRc::from(models.report.clone()));
    app.set_roots(ModelRc::from(models.roots.clone()));
    app.set_exclusions(ModelRc::from(models.exclusions.clone()));

    let state = Rc::new(RefCell::new(UiState {
        artifacts: Vec::new(),
        selected: HashSet::new(),
        config: config::Config::load(),
        sawtooth: 0.0,
    }));

    // ---- état initial ----
    {
        let s = state.borrow();
        app.set_dry_run(s.config.dry_run_default);
        app.set_dry_run_default(s.config.dry_run_default);
        app.global::<Theme>().set_dark(s.config.dark_theme);
        app.global::<Palette>()
            .set_color_scheme(if s.config.dark_theme {
                ColorScheme::Dark
            } else {
                ColorScheme::Light
            });
        app.set_has_roots(!s.config.roots.is_empty());
        app.set_app_version(env!("CARGO_PKG_VERSION").into());
        if !s.config.warnings.is_empty() {
            app.set_startup_warning(s.config.warnings.join("\n").into());
        }
        refresh_roots(&models, &s.config.roots);
        refresh_exclusions(&models, &s.config.exclusions);
    }

    // ---- rappels de l'interface ----
    app.on_scan({
        let weak = app.as_weak();
        let state = state.clone();
        let models = models.clone();
        let tx = tx.clone();
        move || start_scan(&weak.upgrade().unwrap(), &state, &models, &tx)
    });
    app.on_toggle_item({
        let weak = app.as_weak();
        let state = state.clone();
        let models = models.clone();
        move |index| {
            if let Some(app) = weak.upgrade() {
                toggle_item(&app, &state, &models, index);
            }
        }
    });
    app.on_select_all({
        let weak = app.as_weak();
        let state = state.clone();
        let models = models.clone();
        move || {
            if let Some(app) = weak.upgrade() {
                set_all_selected(&app, &state, &models, true);
            }
        }
    });
    app.on_select_none({
        let weak = app.as_weak();
        let state = state.clone();
        let models = models.clone();
        move || {
            if let Some(app) = weak.upgrade() {
                set_all_selected(&app, &state, &models, false);
            }
        }
    });
    app.on_select_invert({
        let weak = app.as_weak();
        let state = state.clone();
        let models = models.clone();
        move || {
            if let Some(app) = weak.upgrade() {
                invert_selection(&app, &state, &models);
            }
        }
    });
    app.on_protect_item({
        let weak = app.as_weak();
        let state = state.clone();
        let models = models.clone();
        move |index| {
            if let Some(app) = weak.upgrade() {
                protect_item(&app, &state, &models, index);
            }
        }
    });
    app.on_open_confirm({
        let weak = app.as_weak();
        let state = state.clone();
        let models = models.clone();
        move || {
            if let Some(app) = weak.upgrade() {
                open_confirm(&app, &state, &models);
            }
        }
    });
    app.on_confirm_clean({
        let weak = app.as_weak();
        let state = state.clone();
        let tx = tx.clone();
        move || {
            if let Some(app) = weak.upgrade() {
                confirm_clean(&app, &state, &tx);
            }
        }
    });
    app.on_cancel_clean({
        let weak = app.as_weak();
        move || {
            if let Some(app) = weak.upgrade() {
                app.set_confirm_visible(false);
            }
        }
    });
    app.on_goto({
        let weak = app.as_weak();
        let tx = tx.clone();
        move |view| {
            if let Some(app) = weak.upgrade() {
                app.set_view(view);
                if view == 2 {
                    enter_tools_view(&app, &tx);
                }
            }
        }
    });
    app.on_add_root({
        let weak = app.as_weak();
        let state = state.clone();
        let models = models.clone();
        move |path| {
            if let Some(app) = weak.upgrade() {
                add_root(&app, &state, &models, &path);
            }
        }
    });
    app.on_remove_root({
        let weak = app.as_weak();
        let state = state.clone();
        let models = models.clone();
        move |index| {
            if let Some(app) = weak.upgrade() {
                remove_root(&app, &state, &models, index);
            }
        }
    });
    app.on_add_exclusion({
        let weak = app.as_weak();
        let state = state.clone();
        let models = models.clone();
        move |pattern| {
            if let Some(app) = weak.upgrade() {
                add_exclusion(&app, &state, &models, &pattern);
            }
        }
    });
    app.on_remove_exclusion({
        let weak = app.as_weak();
        let state = state.clone();
        let models = models.clone();
        move |index| {
            if let Some(app) = weak.upgrade() {
                remove_exclusion(&app, &state, &models, index);
            }
        }
    });
    app.on_set_dry_run_default({
        let weak = app.as_weak();
        let state = state.clone();
        move |value| {
            let save_result = {
                let mut s = state.borrow_mut();
                s.config.dry_run_default = value;
                s.config.save()
            };
            if let Some(app) = weak.upgrade() {
                match save_result {
                    Ok(()) => {
                        app.set_settings_notice(
                            (if value {
                                "Simulation par défaut activée."
                            } else {
                                "Simulation par défaut désactivée."
                            })
                            .into(),
                        );
                        app.set_settings_error("".into());
                    }
                    Err(err) => {
                        app.set_settings_error(format!("Enregistrement impossible : {err}").into());
                        app.set_settings_notice("".into());
                    }
                }
            }
        }
    });
    app.on_set_dark_theme({
        let weak = app.as_weak();
        let state = state.clone();
        move |value| {
            let save_result = {
                let mut s = state.borrow_mut();
                s.config.dark_theme = value;
                s.config.save()
            };
            if let Some(app) = weak.upgrade() {
                app.global::<Theme>().set_dark(value);
                app.global::<Palette>().set_color_scheme(if value {
                    ColorScheme::Dark
                } else {
                    ColorScheme::Light
                });
                match save_result {
                    Ok(()) => {
                        app.set_settings_notice(
                            (if value {
                                "Thème sombre activé."
                            } else {
                                "Thème clair activé."
                            })
                            .into(),
                        );
                        app.set_settings_error("".into());
                    }
                    Err(err) => {
                        app.set_settings_error(format!("Enregistrement impossible : {err}").into());
                        app.set_settings_notice("".into());
                    }
                }
            }
        }
    });
    app.on_docker_df({
        let weak = app.as_weak();
        let tx = tx.clone();
        move || {
            if let Some(app) = weak.upgrade() {
                app.set_docker_busy(true);
            }
            let tx = tx.clone();
            std::thread::spawn(move || {
                let result = tools::docker_df();
                let _ = tx.send(Msg::DockerDf(result));
            });
        }
    });
    app.on_docker_prune({
        let weak = app.as_weak();
        let tx = tx.clone();
        move || {
            if let Some(app) = weak.upgrade() {
                app.set_docker_busy(true);
            }
            let tx = tx.clone();
            std::thread::spawn(move || {
                let result = tools::docker_prune();
                let _ = tx.send(Msg::DockerPrune(result));
            });
        }
    });
    app.on_go_clean({
        let weak = app.as_weak();
        let tx = tx.clone();
        move || {
            if let Some(app) = weak.upgrade() {
                app.set_go_busy(true);
            }
            let tx = tx.clone();
            std::thread::spawn(move || {
                let result = tools::go_clean_cache();
                let _ = tx.send(Msg::GoClean(result));
            });
        }
    });
    app.on_go_refresh({
        let weak = app.as_weak();
        let tx = tx.clone();
        move || {
            if let Some(app) = weak.upgrade() {
                app.set_go_busy(true);
            }
            let tx = tx.clone();
            std::thread::spawn(move || {
                let size = tools::go_cache_size();
                let _ = tx.send(Msg::GoSize(size));
            });
        }
    });

    // ---- minuterie : dépouille le canal et anime la progression ----
    let timer = slint::Timer::default();
    {
        let weak = app.as_weak();
        let state = state.clone();
        let models = models.clone();
        let rx = RefCell::new(rx);
        timer.start(
            slint::TimerMode::Repeated,
            Duration::from_millis(80),
            move || {
                let app = match weak.upgrade() {
                    Some(app) => app,
                    None => return,
                };
                {
                    let inbox = rx.borrow_mut();
                    while let Ok(msg) = inbox.try_recv() {
                        handle_msg(&app, &state, &models, msg);
                    }
                }
                // Barre en dents de scie pendant l'analyse (progression indéterminée).
                if app.get_scanning() && !app.get_cleaning() {
                    let mut s = state.borrow_mut();
                    s.sawtooth = (s.sawtooth + 0.045) % 1.0;
                    app.set_progress_value(s.sawtooth);
                }
            },
        );
    }

    // Analyse automatique au démarrage si des racines existent.
    if app.get_has_roots() {
        start_scan(&app, &state, &models, &tx);
    }

    app.run()
}

// ===========================================================================
// Analyse
// ===========================================================================

fn start_scan(app: &AppWindow, state: &Rc<RefCell<UiState>>, models: &Models, tx: &Sender<Msg>) {
    let (roots, exclusions) = {
        let mut s = state.borrow_mut();
        s.artifacts.clear();
        s.selected.clear();
        (
            s.config.roots.clone(),
            config::Exclusions::new(&s.config.exclusions),
        )
    };

    set_model_rows(&models.artifacts, Vec::new());
    app.set_scanning(true);
    app.set_progress_active(true);
    app.set_progress_value(0.0);
    app.set_status_text("Préparation de l'analyse…".into());
    app.set_scan_subtitle("Analyse en cours…".into());
    app.set_artifact_label("0".into());
    app.set_total_size_text("—".into());
    app.set_has_artifacts(false);
    app.set_selected_count(0);
    app.set_selected_label_short("—".into());
    app.set_clean_label("Nettoyer".into());

    let tx = tx.clone();
    std::thread::spawn(move || {
        let stats = scan::scan_roots(
            &roots,
            &exclusions,
            |artifact| {
                let _ = tx.send(Msg::ScanFound(artifact));
            },
            |visited, current| {
                let _ = tx.send(Msg::ScanProgress {
                    visited,
                    current: current.to_path_buf(),
                });
            },
        );
        let _ = tx.send(Msg::ScanDone {
            visited: stats.visited,
        });
    });
}

// ===========================================================================
// Messages des threads de travail
// ===========================================================================

fn handle_msg(app: &AppWindow, state: &Rc<RefCell<UiState>>, models: &Models, msg: Msg) {
    match msg {
        Msg::ScanFound(artifact) => {
            let mut s = state.borrow_mut();
            s.artifacts.push(artifact.clone());
            models.artifacts.push(artifact_item(&artifact, false));
            let count = s.artifacts.len();
            let total: u64 = s.artifacts.iter().map(|a| a.size).sum();
            app.set_artifact_label(count.to_string().into());
            app.set_total_size_text(human_size(total).into());
            app.set_has_artifacts(true);
        }

        Msg::ScanProgress { visited, current } => {
            let _ = visited;
            app.set_status_text(format!("Analyse : {}", current.display()).into());
        }

        Msg::ScanDone { visited } => {
            {
                let mut s = state.borrow_mut();
                s.artifacts.sort_by(|a, b| b.size.cmp(&a.size));
                let rows: Vec<ArtifactItem> = s
                    .artifacts
                    .iter()
                    .map(|a| artifact_item(a, false))
                    .collect();
                set_model_rows(&models.artifacts, rows);
            }
            let (count, total) = {
                let s = state.borrow();
                (
                    s.artifacts.len(),
                    s.artifacts.iter().map(|a| a.size).sum::<u64>(),
                )
            };
            app.set_scanning(false);
            app.set_progress_active(false);
            app.set_progress_value(0.0);
            app.set_scan_subtitle(format!("{visited} répertoires parcourus").into());
            if count == 0 {
                app.set_status_text("Analyse terminée : aucun artefact reconnu.".into());
            } else {
                app.set_status_text(
                    format!(
                        "Analyse terminée : {count} artefacts, {} au total.",
                        human_size(total)
                    )
                    .into(),
                );
            }
            refresh_selection(app, state);
        }

        Msg::CleanProgress { done, total } => {
            let ratio = if total == 0 {
                0.0
            } else {
                done as f32 / total as f32
            };
            app.set_progress_value(ratio);
            app.set_status_text(format!("Nettoyage : {done}/{total}").into());
        }

        Msg::CleanDone { before, results } => {
            let dry_run = app.get_dry_run();
            let rep = report::Report::build(before, results, dry_run);

            // Détail du rapport.
            let rows: Vec<ReportItem> = rep.items.iter().map(report_item).collect();
            set_model_rows(&models.report, rows);
            app.set_report_before(human_size(rep.before_bytes).into());
            app.set_report_recovered(human_size(rep.recovered_bytes).into());
            app.set_report_after(human_size(rep.after_bytes).into());
            app.set_report_counts_text(
                format!("{} · {} · {}", rep.deleted, rep.simulated, rep.failed).into(),
            );
            app.set_report_dry_run(rep.dry_run);
            app.set_report_empty(false);

            // Met à jour la liste : les artefacts supprimés disparaissent.
            {
                let mut s = state.borrow_mut();
                if !dry_run {
                    let removed: HashSet<PathBuf> = rep
                        .items
                        .iter()
                        .filter(|r| matches!(r.outcome, clean::Outcome::Deleted))
                        .map(|r| r.path.clone())
                        .collect();
                    s.artifacts.retain(|a| !removed.contains(&a.path));
                }
                s.selected.clear();
                let rows: Vec<ArtifactItem> = s
                    .artifacts
                    .iter()
                    .map(|a| artifact_item(a, false))
                    .collect();
                set_model_rows(&models.artifacts, rows);
            }

            app.set_cleaning(false);
            app.set_progress_active(false);
            app.set_progress_value(0.0);
            app.set_status_text(
                (if dry_run {
                    format!(
                        "Simulation terminée : {} seraient récupérés.",
                        human_size(rep.recovered_bytes)
                    )
                } else {
                    format!(
                        "Nettoyage terminé : {} récupérés.",
                        human_size(rep.recovered_bytes)
                    )
                })
                .into(),
            );
            refresh_totals(app, state);
            refresh_selection(app, state);
            app.set_view(1);
        }

        Msg::DockerDf(result) => {
            app.set_docker_busy(false);
            app.set_docker_output(render_tool_output("docker system df", &result).into());
        }

        Msg::DockerPrune(result) => {
            app.set_docker_busy(false);
            app.set_docker_output(render_tool_output("docker system prune -f", &result).into());
        }

        Msg::GoSize(size) => {
            app.set_go_busy(false);
            app.set_go_cache_size(human_size(size).into());
        }

        Msg::GoClean(result) => {
            app.set_go_busy(false);
            app.set_go_output(render_tool_output("go clean -cache -testcache", &result).into());
            if let Some(dir) = tools::go_cache_dir() {
                app.set_go_cache_size(human_size(scan::directory_size(&dir)).into());
            }
        }
    }
}

fn render_tool_output(command: &str, result: &tools::ToolResult) -> String {
    let status = if result.ok { "succès" } else { "échec" };
    if result.output.is_empty() {
        format!("$ {command}\n({status}, aucune sortie)")
    } else {
        format!("$ {command}\n{}", result.output)
    }
}

// ===========================================================================
// Sélection
// ===========================================================================

fn toggle_item(app: &AppWindow, state: &Rc<RefCell<UiState>>, models: &Models, index: i32) {
    let index = index as usize;
    {
        let mut s = state.borrow_mut();
        let Some(artifact) = s.artifacts.get(index) else {
            return;
        };
        if artifact.protected {
            return;
        }
        let path = artifact.path.clone();
        if !s.selected.remove(&path) {
            s.selected.insert(path);
        }
        if let Some(mut item) = models.artifacts.row_data(index) {
            item.selected = s
                .artifacts
                .get(index)
                .is_some_and(|a| s.selected.contains(&a.path));
            models.artifacts.set_row_data(index, item);
        }
    }
    refresh_selection(app, state);
}

fn set_all_selected(app: &AppWindow, state: &Rc<RefCell<UiState>>, models: &Models, value: bool) {
    {
        let mut s = state.borrow_mut();
        s.selected.clear();
        if value {
            let additions: Vec<PathBuf> = s
                .artifacts
                .iter()
                .filter(|a| !a.protected)
                .map(|a| a.path.clone())
                .collect();
            s.selected.extend(additions);
        }
        for index in 0..models.artifacts.row_count() {
            if let Some(mut item) = models.artifacts.row_data(index) {
                item.selected = value && !item.protected;
                models.artifacts.set_row_data(index, item);
            }
        }
    }
    refresh_selection(app, state);
}

fn invert_selection(app: &AppWindow, state: &Rc<RefCell<UiState>>, models: &Models) {
    {
        let mut s = state.borrow_mut();
        // Nouvelle sélection : l'exact opposé de l'actuelle (hors protégés).
        let inverted: HashSet<PathBuf> = s
            .artifacts
            .iter()
            .filter(|a| !a.protected && !s.selected.contains(&a.path))
            .map(|a| a.path.clone())
            .collect();
        s.selected = inverted;
        for index in 0..models.artifacts.row_count() {
            if let Some(mut item) = models.artifacts.row_data(index) {
                item.selected =
                    !item.protected && s.selected.contains(&PathBuf::from(item.path.as_str()));
                models.artifacts.set_row_data(index, item);
            }
        }
    }
    refresh_selection(app, state);
}

/// Recalcule les compteurs et libellés de sélection.
fn refresh_selection(app: &AppWindow, state: &Rc<RefCell<UiState>>) {
    let (count, bytes) = {
        let s = state.borrow();
        let mut count = 0usize;
        let mut bytes = 0u64;
        for artifact in &s.artifacts {
            if !artifact.protected && s.selected.contains(&artifact.path) {
                count += 1;
                bytes += artifact.size;
            }
        }
        (count, bytes)
    };
    if count == 0 {
        app.set_selected_count(0);
        app.set_selected_label_short("—".into());
        app.set_clean_label("Nettoyer".into());
    } else {
        app.set_selected_count(count as i32);
        app.set_selected_label_short(format!("{count} · {}", human_size(bytes)).into());
        app.set_clean_label(format!("Nettoyer ({count} · {})", human_size(bytes)).into());
    }
}

/// Recalcule les totaux globaux (après un nettoyage réel).
fn refresh_totals(app: &AppWindow, state: &Rc<RefCell<UiState>>) {
    let (count, total) = {
        let s = state.borrow();
        (
            s.artifacts.len(),
            s.artifacts.iter().map(|a| a.size).sum::<u64>(),
        )
    };
    app.set_artifact_label(count.to_string().into());
    app.set_has_artifacts(count > 0);
    if count == 0 {
        app.set_total_size_text("—".into());
        app.set_scan_subtitle("Tous les artefacts détectés ont été nettoyés.".into());
    } else {
        app.set_total_size_text(human_size(total).into());
    }
}

// ===========================================================================
// Exclusions
// ===========================================================================

fn protect_item(app: &AppWindow, state: &Rc<RefCell<UiState>>, models: &Models, index: i32) {
    let index = index as usize;
    let Some(item) = models.artifacts.row_data(index) else {
        return;
    };
    let artifact_path = PathBuf::from(item.path.as_str());
    let Some(project_root) = artifact_path.parent().map(|p| p.to_path_buf()) else {
        return;
    };
    let pattern = project_root.to_string_lossy().into_owned();

    let notice = {
        let mut s = state.borrow_mut();
        let already = s.config.exclusions.iter().any(|e| *e == pattern);
        if already {
            s.config.exclusions.retain(|e| *e != pattern);
        } else {
            let _ = s.config.add_exclusion(&pattern);
        }
        let saved = s.config.save().is_ok();
        refresh_exclusions(models, &s.config.exclusions);
        if !saved {
            "Avertissement : impossible d'enregistrer la configuration.".to_string()
        } else if already {
            format!("Protection retirée : {pattern}")
        } else {
            format!("Projet protégé : {pattern}")
        }
    };

    refresh_protections(state, models);
    app.set_settings_notice(notice.into());
    refresh_selection(app, state);
}

/// Recalcule l'état protégé de tous les artefacts après un changement
/// d'exclusions, en décochant les artefacts devenus protégés.
fn refresh_protections(state: &Rc<RefCell<UiState>>, models: &Models) {
    let mut s = state.borrow_mut();
    let exclusions = config::Exclusions::new(&s.config.exclusions);
    for artifact in s.artifacts.iter_mut() {
        artifact.protected = exclusions.is_protected(&artifact.path, &artifact.project_root);
    }
    let newly_protected: Vec<PathBuf> = s
        .artifacts
        .iter()
        .filter(|a| a.protected)
        .map(|a| a.path.clone())
        .collect();
    for path in newly_protected {
        s.selected.remove(&path);
    }
    let rows: Vec<ArtifactItem> = s
        .artifacts
        .iter()
        .map(|a| artifact_item(a, s.selected.contains(&a.path)))
        .collect();
    set_model_rows(&models.artifacts, rows);
}

fn add_exclusion(app: &AppWindow, state: &Rc<RefCell<UiState>>, models: &Models, pattern: &str) {
    let result = {
        let mut s = state.borrow_mut();
        let result = s.config.add_exclusion(pattern);
        let save_failed = s.config.save().is_err();
        refresh_exclusions(models, &s.config.exclusions);
        match result {
            Ok(p) if !save_failed => Ok(p),
            Ok(_) => Err("Ajouté, mais l'enregistrement a échoué.".into()),
            Err(e) => Err(e),
        }
    };
    match result {
        Ok(p) => {
            app.set_exclusion_input("".into());
            app.set_settings_error("".into());
            app.set_settings_notice(format!("Exclusion ajoutée : {p}").into());
        }
        Err(e) => {
            app.set_settings_error(e.into());
            app.set_settings_notice("".into());
        }
    }
    refresh_protections(state, models);
    refresh_selection(app, state);
}

fn remove_exclusion(app: &AppWindow, state: &Rc<RefCell<UiState>>, models: &Models, index: i32) {
    let notice = {
        let mut s = state.borrow_mut();
        s.config.remove_exclusion(index as usize);
        let saved = s.config.save().is_ok();
        refresh_exclusions(models, &s.config.exclusions);
        if saved {
            "Exclusion retirée.".to_string()
        } else {
            "Avertissement : enregistrement impossible.".to_string()
        }
    };
    refresh_protections(state, models);
    app.set_settings_notice(notice.into());
    refresh_selection(app, state);
}

// ===========================================================================
// Racines
// ===========================================================================

fn add_root(app: &AppWindow, state: &Rc<RefCell<UiState>>, models: &Models, raw: &str) {
    let result = {
        let mut s = state.borrow_mut();
        let result = s.config.add_root(raw);
        let save_failed = s.config.save().is_err();
        refresh_roots(models, &s.config.roots);
        let has_roots = !s.config.roots.is_empty();
        match result {
            Ok(path) if !save_failed => Ok((path, has_roots)),
            Ok(_) => Err(("Ajouté, mais l'enregistrement a échoué.".into(), has_roots)),
            Err(e) => Err((e, has_roots)),
        }
    };
    match result {
        Ok((path, has_roots)) => {
            app.set_root_input("".into());
            app.set_has_roots(has_roots);
            app.set_settings_error("".into());
            app.set_settings_notice(format!("Racine ajoutée : {}", path.display()).into());
            app.set_scan_subtitle("Nouvelle racine : relancez l'analyse.".into());
        }
        Err((message, _)) => {
            app.set_settings_error(message.into());
            app.set_settings_notice("".into());
        }
    }
}

fn remove_root(app: &AppWindow, state: &Rc<RefCell<UiState>>, models: &Models, index: i32) {
    let (has_roots, notice) = {
        let mut s = state.borrow_mut();
        s.config.remove_root(index as usize);
        let saved = s.config.save().is_ok();
        refresh_roots(models, &s.config.roots);
        let has_roots = !s.config.roots.is_empty();
        (
            has_roots,
            if saved {
                "Racine retirée.".to_string()
            } else {
                "Avertissement : enregistrement impossible.".to_string()
            },
        )
    };
    app.set_has_roots(has_roots);
    app.set_settings_notice(notice.into());
    if !has_roots {
        app.set_scan_subtitle("Aucune racine configurée.".into());
    }
}

// ===========================================================================
// Nettoyage
// ===========================================================================

fn open_confirm(app: &AppWindow, state: &Rc<RefCell<UiState>>, models: &Models) {
    let s = state.borrow();
    if s.selected.is_empty() {
        app.set_confirm_visible(false);
        return;
    }
    let mut total = 0u64;
    let mut count = 0usize;
    let mut rows = Vec::new();
    for artifact in &s.artifacts {
        if !artifact.protected && s.selected.contains(&artifact.path) {
            rows.push(confirm_item(artifact));
            total += artifact.size;
            count += 1;
        }
    }
    set_model_rows(&models.confirm, rows);
    app.set_confirm_summary(format!("{count} élément(s) · {}", human_size(total)).into());
    app.set_confirm_visible(true);
}

fn confirm_clean(app: &AppWindow, state: &Rc<RefCell<UiState>>, tx: &Sender<Msg>) {
    let (targets, before) = {
        let s = state.borrow();
        let targets: Vec<scan::Artifact> = s
            .artifacts
            .iter()
            .filter(|a| !a.protected && s.selected.contains(&a.path))
            .cloned()
            .collect();
        let before = s.artifacts.iter().map(|a| a.size).sum();
        (targets, before)
    };
    if targets.is_empty() {
        app.set_confirm_visible(false);
        return;
    }

    let dry_run = app.get_dry_run();
    app.set_confirm_visible(false);
    app.set_cleaning(true);
    app.set_progress_active(true);
    app.set_progress_value(0.0);
    app.set_status_text(
        (if dry_run {
            "Simulation en cours…"
        } else {
            "Nettoyage en cours…"
        })
        .into(),
    );

    let tx = tx.clone();
    std::thread::spawn(move || {
        let results = clean::clean_items(&targets, dry_run, |done, total, _path| {
            let _ = tx.send(Msg::CleanProgress { done, total });
        });
        let _ = tx.send(Msg::CleanDone { before, results });
    });
}

// ===========================================================================
// Outils
// ===========================================================================

/// Entrée dans la vue Outils : rafraîchit la disponibilité des commandes et
/// la taille du cache Go en arrière-plan.
fn enter_tools_view(app: &AppWindow, tx: &Sender<Msg>) {
    app.set_docker_available(tools::have_command("docker"));
    let go_available = tools::have_command("go");
    app.set_go_available(go_available);
    if go_available && !app.get_go_busy() {
        app.set_go_busy(true);
        let tx = tx.clone();
        std::thread::spawn(move || {
            let size = tools::go_cache_size();
            let _ = tx.send(Msg::GoSize(size));
        });
    }
}

// ===========================================================================
// Aides modèles
// ===========================================================================

/// Remplace toutes les lignes d'un modèle en conservant l'instance
fn set_model_rows<T: Clone + 'static>(model: &Rc<VecModel<T>>, rows: Vec<T>) {
    while model.row_count() > 0 {
        let last = model.row_count() - 1;
        model.remove(last);
    }
    for row in rows {
        model.push(row);
    }
}

fn refresh_roots(models: &Models, roots: &[PathBuf]) {
    let rows: Vec<RootEntry> = roots
        .iter()
        .map(|path| RootEntry {
            path: path.to_string_lossy().into_owned().into(),
            valid: path.is_dir(),
        })
        .collect();
    set_model_rows(&models.roots, rows);
}

fn refresh_exclusions(models: &Models, exclusions: &[String]) {
    let rows: Vec<ExclusionEntry> = exclusions
        .iter()
        .map(|pattern| ExclusionEntry {
            pattern: pattern.as_str().into(),
        })
        .collect();
    set_model_rows(&models.exclusions, rows);
}

/// Convertit un artefact métier en ligne d'interface.
fn artifact_item(artifact: &scan::Artifact, selected: bool) -> ArtifactItem {
    let (badge, color) = rules::badge_for(&artifact.kind);
    ArtifactItem {
        path: artifact.path.to_string_lossy().into_owned().into(),
        project: artifact.project_name.clone().into(),
        ecosystem: artifact.ecosystem.into(),
        toolchain: artifact.toolchain.clone().into(),
        kind: artifact.kind.clone().into(),
        size_text: human_size(artifact.size).into(),
        selected,
        protected: artifact.protected,
        badge: badge.into(),
        badge_color: slint::Color::from_rgb_u8(color.0, color.1, color.2),
    }
}

fn confirm_item(artifact: &scan::Artifact) -> ReportItem {
    ReportItem {
        path: artifact.path.to_string_lossy().into_owned().into(),
        project: artifact.project_name.clone().into(),
        ecosystem: artifact.ecosystem.into(),
        toolchain: artifact.toolchain.clone().into(),
        size_text: human_size(artifact.size).into(),
        status: 0,
        message: String::new().into(),
    }
}

fn report_item(result: &clean::CleanResult) -> ReportItem {
    let (status, message) = match &result.outcome {
        clean::Outcome::Deleted => (0, String::new()),
        clean::Outcome::Simulated => (1, String::new()),
        clean::Outcome::Failed(err) => (2, err.clone()),
    };
    ReportItem {
        path: result.path.to_string_lossy().into_owned().into(),
        project: result.project.clone().into(),
        ecosystem: result.ecosystem.clone().into(),
        toolchain: result.toolchain.clone().into(),
        size_text: human_size(result.size).into(),
        status,
        message: message.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn set_model_rows_remplace_plusieurs_lignes() {
        let model = Rc::new(VecModel::default());
        set_model_rows(&model, vec![1, 2]);
        set_model_rows(&model, vec![3, 4, 5]);
        assert_eq!(model.row_count(), 3);
        assert_eq!(model.row_data(0), Some(3));
        assert_eq!(model.row_data(2), Some(5));
        set_model_rows(&model, Vec::<i32>::new());
        assert_eq!(model.row_count(), 0);
    }
}
