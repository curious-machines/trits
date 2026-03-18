pub mod app;
pub mod controls;
pub mod cpu_view;
pub mod disasm_view;
pub mod display_view;
pub mod memory_view;

pub use app::DebuggerApp;

pub fn run_debugger(
    program_source: Option<String>,
    program_words: Option<Vec<trit_core::Word>>,
) -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1200.0, 800.0])
            .with_title("Trits Debugger"),
        ..Default::default()
    };
    eframe::run_native(
        "Trits Debugger",
        options,
        Box::new(move |_cc| Ok(Box::new(DebuggerApp::new(program_source, program_words)))),
    )
}
