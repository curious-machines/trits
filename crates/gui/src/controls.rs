use crate::app::DebuggerApp;

fn format_speed(speed: usize) -> String {
    match speed {
        1_000_000 => "1M/frame".to_string(),
        100_000 => "100K/frame".to_string(),
        s if s >= 10000 => format!("{}K/frame", s / 1000),
        s => format!("{s}/frame"),
    }
}

pub fn show_controls(ui: &mut egui::Ui, app: &mut DebuggerApp) {
    ui.horizontal(|ui| {
        // Step button
        if ui.button("\u{23ed} Step").clicked() && !app.cpu.halted {
            app.step_one();
        }

        // Run/Pause toggle
        if app.running {
            if ui.button("\u{23f8} Pause").clicked() {
                app.running = false;
            }
        } else if ui.button("\u{25b6} Run").clicked() && !app.cpu.halted {
            app.running = true;
        }

        // Reset
        if ui.button("\u{21ba} Reset").clicked() {
            app.reset();
        }

        // Speed selector
        ui.separator();
        ui.label("Speed:");
        egui::ComboBox::from_id_salt("speed")
            .selected_text(format_speed(app.run_speed))
            .show_ui(ui, |ui| {
                for &speed in &[1, 10, 100, 1000, 10000, 100_000, 1_000_000] {
                    ui.selectable_value(&mut app.run_speed, speed, format_speed(speed));
                }
            });

        // Ternary/Decimal toggle
        ui.separator();
        ui.checkbox(&mut app.show_ternary, "Ternary");

        // Source editor toggle
        ui.separator();
        if ui.button("\u{1f4dd} Source").clicked() {
            app.show_source_editor = !app.show_source_editor;
        }

        if ui.button("\u{1f5a5} Display").clicked() {
            app.show_display = !app.show_display;
        }

        // Status
        ui.separator();
        if app.cpu.halted {
            ui.colored_label(egui::Color32::RED, "HALTED");
        } else if app.running {
            ui.colored_label(egui::Color32::GREEN, "RUNNING");
        } else {
            ui.label("PAUSED");
        }

        ui.separator();
        ui.label(format!("Cycles: {}", app.cpu.cycle_count));

        // Error display
        if let Some(err) = &app.error_message {
            ui.colored_label(egui::Color32::RED, format!("Error: {err}"));
        }
    });
}
