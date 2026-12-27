include!("../../recursos.rs");

fn main() {
    slint_build::compile_with_config("ui/panel.slint", slint_build::CompilerConfiguration::new().with_style("fluent".into())).expect("las ventanas");
    recursos("Claudito", "Claudito.exe");
}
