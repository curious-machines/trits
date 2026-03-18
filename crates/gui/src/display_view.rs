use display::DisplayState;

use crate::app::DebuggerApp;

pub fn show_display_window(ctx: &egui::Context, app: &mut DebuggerApp) {
    if !app.show_display {
        return;
    }

    let mut open = app.show_display;

    egui::Window::new("Display")
        .open(&mut open)
        .resizable(true)
        .default_size([500.0, 500.0])
        .show(ctx, |ui| {
            let state = DisplayState::from_memory(&app.cpu.memory);

            if !state.enabled {
                ui.label(
                    "Display disabled. Set memory address 65503 to 1 (P) to enable.",
                );
                ui.label(format!(
                    "FB_BASE (addr 65500): {}",
                    app.cpu
                        .memory
                        .read(trit_core::Word::from_i64(65500))
                        .map(|w| w.to_i64())
                        .unwrap_or(0)
                ));
                ui.label(format!("FB_WIDTH (addr 65501): {}", state.width));
                ui.label(format!("FB_HEIGHT (addr 65502): {}", state.height));
                return;
            }

            ui.label(format!(
                "{}x{} @ base {}",
                state.width, state.height, state.fb_base
            ));

            let rgba = state.render_to_rgba(&app.cpu.memory);

            // Create/update texture
            let size = [state.width as usize, state.height as usize];
            let image = egui::ColorImage::from_rgba_unmultiplied(size, &rgba);
            let texture = ui.ctx().load_texture(
                "display_fb",
                image,
                egui::TextureOptions::NEAREST, // Nearest-neighbor for pixel art look
            );

            // Calculate scaling to fit the window while maintaining aspect ratio
            let available = ui.available_size();
            let aspect = state.width as f32 / state.height as f32;
            let display_size = if available.x / available.y > aspect {
                egui::vec2(available.y * aspect, available.y)
            } else {
                egui::vec2(available.x, available.x / aspect)
            };

            ui.image(egui::load::SizedTexture::new(texture.id(), display_size));
        });

    app.show_display = open;
}
