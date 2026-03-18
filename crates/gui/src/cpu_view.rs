use crate::app::DebuggerApp;

const REG_NAMES: [&str; 27] = [
    "R0/ZERO", "R1/RA", "R2/SP", "R3/FP",
    "R4", "R5", "R6", "R7",
    "R8", "R9", "R10", "R11",
    "R12", "R13", "R14", "R15",
    "R16", "R17", "R18", "R19",
    "R20", "R21", "R22", "R23",
    "R24", "R25", "R26/GP",
];

pub fn show_cpu_view(ui: &mut egui::Ui, app: &DebuggerApp) {
    ui.heading("Registers");
    ui.separator();

    egui::ScrollArea::vertical().show(ui, |ui| {
        egui::Grid::new("registers_grid")
            .striped(true)
            .min_col_width(0.0)
            .show(ui, |ui| {
                // Header
                ui.label(egui::RichText::new("Name").strong());
                ui.label(egui::RichText::new("Value").strong());
                if app.show_ternary {
                    ui.label(egui::RichText::new("Ternary").strong());
                }
                ui.end_row();

                for i in 0..27u8 {
                    let val = app.cpu.read_reg(i);
                    let changed = val != app.prev_registers[i as usize];
                    let decimal = val.to_i64();

                    let name_text = egui::RichText::new(REG_NAMES[i as usize])
                        .family(egui::FontFamily::Monospace);
                    let name_text = if changed {
                        name_text.color(egui::Color32::from_rgb(255, 200, 50))
                    } else {
                        name_text
                    };
                    ui.label(name_text);

                    let val_str = format!("{decimal}");
                    let val_text = egui::RichText::new(&val_str)
                        .family(egui::FontFamily::Monospace);
                    let val_text = if changed {
                        val_text.color(egui::Color32::from_rgb(255, 200, 50))
                    } else if decimal != 0 {
                        val_text.color(egui::Color32::WHITE)
                    } else {
                        val_text.color(egui::Color32::DARK_GRAY)
                    };
                    ui.label(val_text);

                    if app.show_ternary {
                        let tern_text = egui::RichText::new(format!("{val}"))
                            .family(egui::FontFamily::Monospace)
                            .size(10.0);
                        ui.label(tern_text);
                    }

                    ui.end_row();
                }

                // Separator
                ui.label("");
                ui.end_row();

                // PC
                let pc_val = app.cpu.pc.to_i64();
                let pc_changed = app.cpu.pc != app.prev_pc;
                let pc_text = egui::RichText::new("PC")
                    .family(egui::FontFamily::Monospace)
                    .strong();
                ui.label(pc_text);
                let pc_val_text = egui::RichText::new(format!("{pc_val}"))
                    .family(egui::FontFamily::Monospace);
                let pc_val_text = if pc_changed {
                    pc_val_text.color(egui::Color32::from_rgb(255, 200, 50))
                } else {
                    pc_val_text
                };
                ui.label(pc_val_text);
                if app.show_ternary {
                    ui.label(
                        egui::RichText::new(format!("{}", app.cpu.pc))
                            .family(egui::FontFamily::Monospace)
                            .size(10.0),
                    );
                }
                ui.end_row();

                // Condition trit
                ui.label(
                    egui::RichText::new("Cond")
                        .family(egui::FontFamily::Monospace),
                );
                ui.label(
                    egui::RichText::new(format!("{:?}", app.cpu.condition))
                        .family(egui::FontFamily::Monospace),
                );
                ui.end_row();

                // Overflow trit
                ui.label(
                    egui::RichText::new("Overflow")
                        .family(egui::FontFamily::Monospace),
                );
                ui.label(
                    egui::RichText::new(format!("{:?}", app.cpu.overflow))
                        .family(egui::FontFamily::Monospace),
                );
                ui.end_row();

                // FP exception trit
                ui.label(
                    egui::RichText::new("FP Exc")
                        .family(egui::FontFamily::Monospace),
                );
                ui.label(
                    egui::RichText::new(format!("{:?}", app.cpu.fp_exception))
                        .family(egui::FontFamily::Monospace),
                );
                ui.end_row();
            });
    });
}
