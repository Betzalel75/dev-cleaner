//! Captures de l'interface sans écran (headless).
//!
//! Vérifie le rendu des quatre vues et de la boîte de confirmation dans un
//! environnement sans affichage (CI, conteneur) : `take_snapshot` rend la
//! fenêtre avec le moteur logiciel, puis l'image est écrite en PNG.
//!
//! Usage : cargo run --example screenshot -- <dossier_de_sortie>

use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Platform, WindowAdapter};
use slint::private_unstable_api::re_exports::ColorScheme;
use slint::{ModelRc, VecModel};
use std::rc::Rc;

slint::include_modules!();

/// Plateforme minimale : une seule fenêtre, rendue à la demande.
struct HeadlessPlatform {
    window: Rc<MinimalSoftwareWindow>,
}

impl Platform for HeadlessPlatform {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        Ok(self.window.clone())
    }
}

fn color(r: u8, g: u8, b: u8) -> slint::Color {
    slint::Color::from_rgb_u8(r, g, b)
}

fn artifact(
    path: &str,
    project: &str,
    ecosystem: &str,
    toolchain: &str,
    kind: &str,
    size_text: &str,
    selected: bool,
    protected: bool,
    badge: &str,
    badge_color: slint::Color,
) -> ArtifactItem {
    ArtifactItem {
        path: path.into(),
        project: project.into(),
        ecosystem: ecosystem.into(),
        toolchain: toolchain.into(),
        kind: kind.into(),
        size_text: size_text.into(),
        selected,
        protected,
        badge: badge.into(),
        badge_color,
    }
}

fn main() {
    let out_dir = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "screenshots".into());
    std::fs::create_dir_all(&out_dir).expect("création du dossier de sortie");

    let window = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(HeadlessPlatform {
        window: window.clone(),
    }))
    .expect("installation de la plateforme headless");

    let app = AppWindow::new().expect("création de la fenêtre");
    app.global::<Palette>().set_color_scheme(ColorScheme::Light);
    window.set_size(slint::PhysicalSize::new(1020, 680));

    // ------------------------------------------------------------------
    // Données de démonstration
    // ------------------------------------------------------------------
    app.set_app_version(env!("CARGO_PKG_VERSION").into());
    app.set_has_roots(true);
    app.set_has_artifacts(true);
    app.set_artifact_label("8".into());
    app.set_total_size_text("4,2 Gio".into());
    app.set_selected_count(3);
    app.set_selected_label_short("3 · 1,7 Gio".into());
    app.set_clean_label("Nettoyer (3 · 1,7 Gio)".into());
    app.set_scan_subtitle("1 247 répertoires parcourus".into());
    app.set_status_text("Analyse terminée : 8 artefacts, 4,2 Gio au total.".into());

    let artifacts = vec![
        artifact(
            "/home/dev/Projects/api-gateway/target",
            "api-gateway",
            "Rust / Maven",
            "cargo",
            "target",
            "1,8 Gio",
            true,
            false,
            "RS",
            color(234, 88, 14),
        ),
        artifact(
            "/home/dev/Projects/web-app/node_modules",
            "web-app",
            "Node.js",
            "pnpm",
            "node_modules",
            "980,0 Mio",
            true,
            false,
            "JS",
            color(22, 163, 74),
        ),
        artifact(
            "/home/dev/Projects/web-app/.next",
            "web-app",
            "Next.js",
            "pnpm",
            ".next",
            "420,0 Mio",
            false,
            false,
            "NW",
            color(30, 41, 59),
        ),
        artifact(
            "/home/dev/Projects/dash/.svelte-kit",
            "dash",
            "SvelteKit",
            "npm",
            ".svelte-kit",
            "310,0 Mio",
            false,
            false,
            "SV",
            color(230, 41, 30),
        ),
        artifact(
            "/home/dev/Work/client-prod/node_modules",
            "client-prod",
            "Node.js",
            "yarn",
            "node_modules",
            "260,0 Mio",
            false,
            true,
            "JS",
            color(22, 163, 74),
        ),
        artifact(
            "/home/dev/Projects/ml-pipeline/__pycache__",
            "ml-pipeline",
            "Python (bytecode)",
            "pip",
            "__pycache__",
            "48,0 Mio",
            false,
            false,
            "PY",
            color(37, 99, 235),
        ),
        artifact(
            "/home/dev/Projects/legacy-jvm/build",
            "legacy-jvm",
            "Build (Gradle/CMake)",
            "gradle",
            "build",
            "120,0 Mio",
            true,
            false,
            "BL",
            color(124, 58, 237),
        ),
        artifact(
            "/home/dev/Projects/robot/cmake-build-debug",
            "robot",
            "CMake",
            "cmake",
            "cmake-build-debug",
            "96,0 Mio",
            false,
            false,
            "CM",
            color(71, 85, 105),
        ),
    ];
    app.set_artifacts(ModelRc::new(VecModel::from(artifacts)));

    app.set_roots(ModelRc::new(VecModel::from(vec![
        RootEntry {
            path: "/home/dev/Projects".into(),
            valid: true,
        },
        RootEntry {
            path: "/home/dev/Work".into(),
            valid: true,
        },
        RootEntry {
            path: "/mnt/ancien".into(),
            valid: false,
        },
    ])));
    app.set_exclusions(ModelRc::new(VecModel::from(vec![
        ExclusionEntry {
            pattern: "/home/dev/Work/client-prod".into(),
        },
        ExclusionEntry {
            pattern: "*-infra".into(),
        },
    ])));

    app.show().expect("affichage de la fenêtre");

    // ------------------------------------------------------------------
    // Vue Analyse
    // ------------------------------------------------------------------
    app.set_view(0);
    snapshot(&app, &format!("{out_dir}/01-analyse.png"));

    // ------------------------------------------------------------------
    // Boîte de confirmation
    // ------------------------------------------------------------------
    let confirm = vec![
        ReportItem {
            path: "/home/dev/Projects/api-gateway/target".into(),
            project: "api-gateway".into(),
            ecosystem: "Rust / Maven".into(),
            toolchain: "cargo".into(),
            size_text: "1,8 Gio".into(),
            status: 0,
            message: String::new().into(),
        },
        ReportItem {
            path: "/home/dev/Projects/web-app/node_modules".into(),
            project: "web-app".into(),
            ecosystem: "Node.js".into(),
            toolchain: "pnpm".into(),
            size_text: "980,0 Mio".into(),
            status: 0,
            message: String::new().into(),
        },
        ReportItem {
            path: "/home/dev/Projects/legacy-jvm/build".into(),
            project: "legacy-jvm".into(),
            ecosystem: "Build (Gradle/CMake)".into(),
            toolchain: "gradle".into(),
            size_text: "120,0 Mio".into(),
            status: 0,
            message: String::new().into(),
        },
    ];
    app.set_confirm_items(ModelRc::new(VecModel::from(confirm)));
    app.set_confirm_summary("3 élément(s) · 2,8 Gio".into());
    app.set_confirm_visible(true);
    snapshot(&app, &format!("{out_dir}/02-confirmation.png"));
    app.set_confirm_visible(false);

    // ------------------------------------------------------------------
    // Vue Rapport (nettoyage réel)
    // ------------------------------------------------------------------
    app.set_view(1);
    app.set_report_empty(false);
    app.set_report_before("4,2 Gio".into());
    app.set_report_recovered("2,8 Gio".into());
    app.set_report_after("1,4 Gio".into());
    app.set_report_counts_text("2 · 0 · 1".into());
    app.set_report_dry_run(false);
    let report = vec![
        ReportItem {
            path: "/home/dev/Projects/api-gateway/target".into(),
            project: "api-gateway".into(),
            ecosystem: "Rust / Maven".into(),
            toolchain: "cargo".into(),
            size_text: "1,8 Gio".into(),
            status: 0,
            message: String::new().into(),
        },
        ReportItem {
            path: "/home/dev/Projects/web-app/node_modules".into(),
            project: "web-app".into(),
            ecosystem: "Node.js".into(),
            toolchain: "pnpm".into(),
            size_text: "980,0 Mio".into(),
            status: 0,
            message: String::new().into(),
        },
        ReportItem {
            path: "/home/dev/Projects/dash/.svelte-kit".into(),
            project: "dash".into(),
            ecosystem: "SvelteKit".into(),
            toolchain: "npm".into(),
            size_text: "310,0 Mio".into(),
            status: 2,
            message: "Permission refusée (lire la section « Tests » du README)".into(),
        },
        ReportItem {
            path: "/home/dev/Projects/ml-pipeline/__pycache__".into(),
            project: "ml-pipeline".into(),
            ecosystem: "Python (bytecode)".into(),
            toolchain: "pip".into(),
            size_text: "48,0 Mio".into(),
            status: 1,
            message: String::new().into(),
        },
    ];
    app.set_report_items(ModelRc::new(VecModel::from(report)));
    snapshot(&app, &format!("{out_dir}/03-rapport.png"));

    // Rapport en mode simulation.
    app.set_report_dry_run(true);
    app.set_report_recovered("2,9 Gio".into());
    snapshot(&app, &format!("{out_dir}/04-rapport-simulation.png"));
    app.set_report_dry_run(false);

    // ------------------------------------------------------------------
    // Vue Outils
    // ------------------------------------------------------------------
    app.set_view(2);
    app.set_docker_available(true);
    app.set_go_available(true);
    app.set_go_cache_size("1,4 Gio".into());
    app.set_docker_output(
        "$ docker system df\nTYPE            TOTAL     ACTIVE    SIZE      RECLAIMABLE\n\
         Images          14        6         3.2GB     1.9GB (59%)\n\
         Containers      9         3         410MB     382MB (93%)\n\
         Local Volumes   5         3         1.1GB     0B (0%)\n\
         Build Cache     22        0         856MB     856MB"
            .into(),
    );
    snapshot(&app, &format!("{out_dir}/05-outils.png"));

    // ------------------------------------------------------------------
    // Vue Paramètres
    // ------------------------------------------------------------------
    app.set_view(3);
    app.set_settings_notice("Racine ajoutée : /home/dev/Work".into());
    snapshot(&app, &format!("{out_dir}/06-parametres.png"));

    // ------------------------------------------------------------------
    // Thème sombre
    // ------------------------------------------------------------------
    app.set_settings_notice("".into());
    app.global::<Theme>().set_dark(true);
    app.global::<Palette>().set_color_scheme(ColorScheme::Dark);
    app.set_view(0);
    settle();
    snapshot(&app, &format!("{out_dir}/07-analyse-sombre.png"));
    app.set_view(3);
    settle();
    snapshot(&app, &format!("{out_dir}/08-parametres-sombre.png"));

    println!("Captures écrites dans {out_dir}/");
}

/// Laisse les animations de thème se terminer avant une capture.
fn settle() {
    std::thread::sleep(std::time::Duration::from_millis(150));
    slint::platform::update_timers_and_animations();
}

/// Rend la fenêtre avec le moteur logiciel et écrit un PNG.
fn snapshot(app: &AppWindow, path: &str) {
    let buffer = app.window().take_snapshot().expect("rendu de la fenêtre");
    let file = std::fs::File::create(path).expect("création du PNG");
    let writer = std::io::BufWriter::new(file);
    let mut encoder = png::Encoder::new(writer, buffer.width(), buffer.height());
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut png_writer = encoder.write_header().expect("en-tête PNG");
    let raw: Vec<u8> = buffer
        .as_slice()
        .iter()
        .flat_map(|pixel| [pixel.r, pixel.g, pixel.b, pixel.a])
        .collect();
    png_writer.write_image_data(&raw).expect("écriture du PNG");
    png_writer.finish().expect("finalisation du PNG");
}
