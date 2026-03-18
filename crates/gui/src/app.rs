use std::collections::HashSet;

use processor::cpu::DEFAULT_MEMORY_SIZE;
use processor::{Cpu, ExecuteResult};
use trit_core::Word;

use crate::controls;
use crate::cpu_view;
use crate::disasm_view;
use crate::memory_view;

pub struct DebuggerApp {
    pub(crate) cpu: Cpu,
    pub(crate) program_words: Vec<Word>,
    pub(crate) source_text: String,

    // Execution state
    pub(crate) running: bool,
    pub(crate) run_speed: usize,
    pub(crate) error_message: Option<String>,

    // Breakpoints
    pub(crate) breakpoints: HashSet<i64>,

    // UI state
    pub(crate) memory_addr_input: String,
    pub(crate) memory_view_addr: i64,
    pub(crate) memory_view_rows: usize,
    pub(crate) show_ternary: bool,

    // Source editor
    pub(crate) show_source_editor: bool,
    pub(crate) source_editor_text: String,
    pub(crate) assembly_error: Option<String>,

    // Display window
    pub(crate) show_display: bool,

    // Previous register values for change highlighting
    pub(crate) prev_registers: [Word; 27],
    pub(crate) prev_pc: Word,
}

impl DebuggerApp {
    pub fn new(
        program_source: Option<String>,
        program_words: Option<Vec<Word>>,
    ) -> Self {
        let source_text = program_source.clone().unwrap_or_default();

        // If we have words use those; otherwise try assembling the source
        let words = if let Some(w) = program_words {
            w
        } else if !source_text.is_empty() {
            match asm::assemble(&source_text) {
                Ok(result) => result.words,
                Err(_) => Vec::new(),
            }
        } else {
            Vec::new()
        };

        let mut cpu = Cpu::new(DEFAULT_MEMORY_SIZE);
        if !words.is_empty() {
            cpu.load_program(&words);
        }

        DebuggerApp {
            prev_registers: cpu.registers,
            prev_pc: cpu.pc,
            cpu,
            program_words: words,
            source_text: source_text.clone(),
            running: false,
            run_speed: 1,
            error_message: None,
            breakpoints: HashSet::new(),
            memory_addr_input: String::from("0"),
            memory_view_addr: 0,
            memory_view_rows: 32,
            show_ternary: false,
            show_source_editor: false,
            source_editor_text: source_text,
            assembly_error: None,
            show_display: false,
        }
    }

    pub(crate) fn step_one(&mut self) {
        self.prev_registers = self.cpu.registers;
        self.prev_pc = self.cpu.pc;
        self.error_message = None;
        match self.cpu.step() {
            Ok(ExecuteResult::Halt) => {
                self.running = false;
            }
            Ok(ExecuteResult::Continue) => {}
            Err(e) => {
                self.error_message = Some(format!("{e}"));
                self.running = false;
            }
        }
    }

    pub(crate) fn reset(&mut self) {
        self.cpu.reset();
        self.cpu.memory.clear();
        if !self.program_words.is_empty() {
            self.cpu.load_program(&self.program_words);
        }
        self.running = false;
        self.error_message = None;
        self.prev_registers = self.cpu.registers;
        self.prev_pc = self.cpu.pc;
    }

    pub(crate) fn assemble_and_load(&mut self) {
        match asm::assemble(&self.source_editor_text) {
            Ok(result) => {
                self.program_words = result.words;
                self.source_text = self.source_editor_text.clone();
                self.assembly_error = None;
                self.cpu.reset();
                self.cpu.memory.clear();
                self.cpu.load_program(&self.program_words);
                self.running = false;
                self.error_message = None;
                self.prev_registers = self.cpu.registers;
                self.prev_pc = self.cpu.pc;
            }
            Err(e) => {
                self.assembly_error = Some(format!("{e}"));
            }
        }
    }

}

/// Map an egui key to an integer keycode (ASCII-like).
fn key_to_code(key: egui::Key) -> Option<i64> {
    match key {
        egui::Key::A => Some(65),
        egui::Key::B => Some(66),
        egui::Key::C => Some(67),
        egui::Key::D => Some(68),
        egui::Key::E => Some(69),
        egui::Key::F => Some(70),
        egui::Key::G => Some(71),
        egui::Key::H => Some(72),
        egui::Key::I => Some(73),
        egui::Key::J => Some(74),
        egui::Key::K => Some(75),
        egui::Key::L => Some(76),
        egui::Key::M => Some(77),
        egui::Key::N => Some(78),
        egui::Key::O => Some(79),
        egui::Key::P => Some(80),
        egui::Key::Q => Some(81),
        egui::Key::R => Some(82),
        egui::Key::S => Some(83),
        egui::Key::T => Some(84),
        egui::Key::U => Some(85),
        egui::Key::V => Some(86),
        egui::Key::W => Some(87),
        egui::Key::X => Some(88),
        egui::Key::Y => Some(89),
        egui::Key::Z => Some(90),
        egui::Key::Num0 => Some(48),
        egui::Key::Num1 => Some(49),
        egui::Key::Num2 => Some(50),
        egui::Key::Num3 => Some(51),
        egui::Key::Num4 => Some(52),
        egui::Key::Num5 => Some(53),
        egui::Key::Num6 => Some(54),
        egui::Key::Num7 => Some(55),
        egui::Key::Num8 => Some(56),
        egui::Key::Num9 => Some(57),
        egui::Key::Space => Some(32),
        egui::Key::Enter => Some(10),
        egui::Key::Escape => Some(27),
        egui::Key::ArrowUp => Some(128),
        egui::Key::ArrowDown => Some(129),
        egui::Key::ArrowLeft => Some(130),
        egui::Key::ArrowRight => Some(131),
        egui::Key::Backspace => Some(8),
        egui::Key::Tab => Some(9),
        _ => None,
    }
}

impl eframe::App for DebuggerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Capture keyboard input for the CPU
        ctx.input(|i| {
            for event in &i.events {
                if let egui::Event::Key { key, pressed: true, .. } = event {
                    if let Some(keycode) = key_to_code(*key) {
                        self.cpu.io.push_key(keycode);
                        // If keyboard interrupt is enabled, request interrupt 1
                        if self.cpu.io.keyboard_interrupt_enabled {
                            self.cpu.request_interrupt(1);
                        }
                    }
                }
            }
        });

        // Auto-stepping when running
        if self.running && !self.cpu.halted {
            for _ in 0..self.run_speed {
                if self.cpu.halted {
                    self.running = false;
                    break;
                }
                // Check breakpoint before stepping (but not on the first instruction after "Run")
                let pc_val = self.cpu.pc.to_i64();
                if self.breakpoints.contains(&pc_val)
                    && self.cpu.cycle_count > 0
                    && pc_val != self.prev_pc.to_i64()
                {
                    self.running = false;
                    break;
                }
                self.step_one();
            }
            ctx.request_repaint();
        }

        // Top panel: controls
        egui::TopBottomPanel::top("controls").show(ctx, |ui| {
            controls::show_controls(ui, self);
        });

        // Bottom panel: memory viewer
        egui::TopBottomPanel::bottom("memory")
            .resizable(true)
            .min_height(150.0)
            .default_height(250.0)
            .show(ctx, |ui| {
                memory_view::show_memory_view(ui, self);
            });

        // Left panel: registers
        egui::SidePanel::left("registers")
            .resizable(true)
            .default_width(280.0)
            .show(ctx, |ui| {
                cpu_view::show_cpu_view(ui, self);
            });

        // Central panel: disassembly
        egui::CentralPanel::default().show(ctx, |ui| {
            if self.program_words.is_empty() {
                ui.centered_and_justified(|ui| {
                    ui.label(
                        egui::RichText::new(
                            "No program loaded.\nOpen the Source Editor to write and assemble a program,\nor launch with a file argument.",
                        )
                        .size(16.0)
                        .color(egui::Color32::GRAY),
                    );
                });
            } else {
                disasm_view::show_disasm_view(ui, self);
            }
        });

        // Source editor window
        if self.show_source_editor {
            let mut open = self.show_source_editor;
            egui::Window::new("Source Editor")
                .open(&mut open)
                .default_size([500.0, 400.0])
                .resizable(true)
                .show(ctx, |ui| {
                    if ui.button("Assemble & Load").clicked() {
                        self.assemble_and_load();
                    }
                    if let Some(err) = &self.assembly_error {
                        ui.colored_label(
                            egui::Color32::RED,
                            format!("Error: {err}"),
                        );
                    }
                    ui.separator();
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        ui.add(
                            egui::TextEdit::multiline(&mut self.source_editor_text)
                                .font(egui::TextStyle::Monospace)
                                .desired_width(f32::INFINITY)
                                .desired_rows(20),
                        );
                    });
                });
            self.show_source_editor = open;
        }

        // Display window
        crate::display_view::show_display_window(ctx, self);

        // Request periodic repaint when display is visible and enabled so
        // the framebuffer stays up-to-date (~60 fps).
        if self.show_display {
            let state = display::DisplayState::from_memory(&self.cpu.memory);
            if state.enabled {
                ctx.request_repaint_after(std::time::Duration::from_millis(16));
            }
        }
    }
}
