use processor::decode;
use trit_core::Word;

use crate::app::DebuggerApp;
use crate::disasm_view::format_instruction;

pub fn show_memory_view(ui: &mut egui::Ui, app: &mut DebuggerApp) {
    ui.heading("Memory");

    ui.horizontal(|ui| {
        ui.label("Address:");
        let response = ui.add(
            egui::TextEdit::singleline(&mut app.memory_addr_input)
                .font(egui::TextStyle::Monospace)
                .desired_width(80.0),
        );
        if ui.button("Go").clicked() || response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            if let Ok(addr) = app.memory_addr_input.trim().parse::<i64>() {
                app.memory_view_addr = addr.max(0);
            }
        }

        ui.separator();

        if ui.button("\u{2190} Prev").clicked() {
            app.memory_view_addr = (app.memory_view_addr - app.memory_view_rows as i64).max(0);
            app.memory_addr_input = app.memory_view_addr.to_string();
        }
        if ui.button("Next \u{2192}").clicked() {
            app.memory_view_addr += app.memory_view_rows as i64;
            app.memory_addr_input = app.memory_view_addr.to_string();
        }

        ui.separator();

        ui.label("Rows:");
        egui::ComboBox::from_id_salt("mem_rows")
            .selected_text(format!("{}", app.memory_view_rows))
            .show_ui(ui, |ui| {
                for &count in &[16, 32, 64, 128] {
                    ui.selectable_value(&mut app.memory_view_rows, count, format!("{count}"));
                }
            });
    });

    ui.separator();

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            egui::Grid::new("memory_grid")
                .striped(true)
                .min_col_width(0.0)
                .show(ui, |ui| {
                    // Header
                    ui.label(egui::RichText::new("Addr").strong());
                    ui.label(egui::RichText::new("Decimal").strong());
                    if app.show_ternary {
                        ui.label(egui::RichText::new("Ternary").strong());
                    }
                    ui.label(egui::RichText::new("Instruction").strong());
                    ui.end_row();

                    let base = app.memory_view_addr;
                    for row in 0..app.memory_view_rows {
                        let addr = base + row as i64;
                        if addr < 0 {
                            continue;
                        }
                        let word_addr = Word::from_i64(addr);
                        let word = match app.cpu.memory.read(word_addr) {
                            Ok(w) => w,
                            Err(_) => {
                                ui.label(
                                    egui::RichText::new(format!("{addr:>6}"))
                                        .family(egui::FontFamily::Monospace)
                                        .color(egui::Color32::GRAY),
                                );
                                ui.label(
                                    egui::RichText::new("---")
                                        .family(egui::FontFamily::Monospace)
                                        .color(egui::Color32::DARK_GRAY),
                                );
                                ui.end_row();
                                continue;
                            }
                        };

                        let is_pc = addr == app.cpu.pc.to_i64();

                        // Address
                        let addr_color = if is_pc {
                            egui::Color32::from_rgb(100, 200, 100)
                        } else {
                            egui::Color32::GRAY
                        };
                        ui.label(
                            egui::RichText::new(format!("{addr:>6}"))
                                .family(egui::FontFamily::Monospace)
                                .color(addr_color),
                        );

                        // Decimal value
                        let val = word.to_i64();
                        let val_color = if val != 0 {
                            egui::Color32::WHITE
                        } else {
                            egui::Color32::DARK_GRAY
                        };
                        ui.label(
                            egui::RichText::new(format!("{val:>12}"))
                                .family(egui::FontFamily::Monospace)
                                .color(val_color),
                        );

                        // Ternary value
                        if app.show_ternary {
                            ui.label(
                                egui::RichText::new(format!("{word}"))
                                    .family(egui::FontFamily::Monospace)
                                    .size(10.0),
                            );
                        }

                        // Decoded instruction
                        if word != Word::ZERO {
                            let instr = decode::decode(word);
                            ui.label(
                                egui::RichText::new(format_instruction(&instr))
                                    .family(egui::FontFamily::Monospace)
                                    .color(egui::Color32::from_rgb(180, 180, 220)),
                            );
                        } else {
                            ui.label(
                                egui::RichText::new("")
                                    .family(egui::FontFamily::Monospace),
                            );
                        }

                        ui.end_row();
                    }
                });
        });
}
