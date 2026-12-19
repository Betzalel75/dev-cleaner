//! Compilation de l'interface Slint (style Fluent).

fn main() {
    let config = slint_build::CompilerConfiguration::new()
        .with_style("fluent".into());
    slint_build::compile_with_config("ui/app.slint", config)
        .expect("échec de la compilation de l'interface Slint");
}
