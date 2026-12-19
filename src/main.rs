//! dev-cleaner nettoyage des artefacts de développement, interface Slint.

slint::include_modules!();

mod app;

fn main() {
    if let Err(err) = app::run() {
        eprintln!("Erreur : {err}");
        std::process::exit(1);
    }
}
