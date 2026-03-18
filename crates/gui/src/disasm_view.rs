use processor::Instruction;
use processor::decode;

use crate::app::DebuggerApp;

/// Format a register index as a name string.
fn reg_name(idx: u8) -> String {
    match idx {
        0 => "R0".to_string(),
        1 => "R1".to_string(),
        2 => "R2".to_string(),
        3 => "R3".to_string(),
        _ => format!("R{idx}"),
    }
}

/// Format an instruction as assembly-like text.
pub fn format_instruction(instr: &Instruction) -> String {
    match *instr {
        // Integer ALU
        Instruction::Add { rd, rs1, rs2 } => format!("ADD    {}, {}, {}", reg_name(rd), reg_name(rs1), reg_name(rs2)),
        Instruction::Sub { rd, rs1, rs2 } => format!("SUB    {}, {}, {}", reg_name(rd), reg_name(rs1), reg_name(rs2)),
        Instruction::Mul { rd, rs1, rs2 } => format!("MUL    {}, {}, {}", reg_name(rd), reg_name(rs1), reg_name(rs2)),
        Instruction::Div { rd, rs1, rs2 } => format!("DIV    {}, {}, {}", reg_name(rd), reg_name(rs1), reg_name(rs2)),
        Instruction::Mod { rd, rs1, rs2 } => format!("MOD    {}, {}, {}", reg_name(rd), reg_name(rs1), reg_name(rs2)),
        Instruction::Neg { rd, rs1 } => format!("NEG    {}, {}", reg_name(rd), reg_name(rs1)),
        Instruction::Cmp { rs1, rs2 } => format!("CMP    {}, {}", reg_name(rs1), reg_name(rs2)),
        Instruction::Mulh { rd, rs1, rs2 } => format!("MULH   {}, {}, {}", reg_name(rd), reg_name(rs1), reg_name(rs2)),
        Instruction::Abs { rd, rs1 } => format!("ABS    {}, {}", reg_name(rd), reg_name(rs1)),

        // Ternary Logic
        Instruction::TMin { rd, rs1, rs2 } => format!("TMIN   {}, {}, {}", reg_name(rd), reg_name(rs1), reg_name(rs2)),
        Instruction::TMax { rd, rs1, rs2 } => format!("TMAX   {}, {}, {}", reg_name(rd), reg_name(rs1), reg_name(rs2)),
        Instruction::TCons { rd, rs1, rs2 } => format!("TCONS  {}, {}, {}", reg_name(rd), reg_name(rs1), reg_name(rs2)),
        Instruction::TAny { rd, rs1, rs2 } => format!("TANY   {}, {}, {}", reg_name(rd), reg_name(rs1), reg_name(rs2)),
        Instruction::TSum { rd, rs1, rs2 } => format!("TSUM   {}, {}, {}", reg_name(rd), reg_name(rs1), reg_name(rs2)),
        Instruction::TMul { rd, rs1, rs2 } => format!("TMUL   {}, {}, {}", reg_name(rd), reg_name(rs1), reg_name(rs2)),
        Instruction::TNot { rd, rs1 } => format!("TNOT   {}, {}", reg_name(rd), reg_name(rs1)),
        Instruction::TShift { rd, rs1 } => format!("TSHIFT {}, {}", reg_name(rd), reg_name(rs1)),
        Instruction::TInv { rd, rs1 } => format!("TINV   {}, {}", reg_name(rd), reg_name(rs1)),

        // Shifts
        Instruction::Shl { rd, rs1, rs2 } => format!("SHL    {}, {}, {}", reg_name(rd), reg_name(rs1), reg_name(rs2)),
        Instruction::Shr { rd, rs1, rs2 } => format!("SHR    {}, {}, {}", reg_name(rd), reg_name(rs1), reg_name(rs2)),
        Instruction::Shrl { rd, rs1, rs2 } => format!("SHRL   {}, {}, {}", reg_name(rd), reg_name(rs1), reg_name(rs2)),
        Instruction::Rotl { rd, rs1, rs2 } => format!("ROTL   {}, {}, {}", reg_name(rd), reg_name(rs1), reg_name(rs2)),
        Instruction::Rotr { rd, rs1, rs2 } => format!("ROTR   {}, {}, {}", reg_name(rd), reg_name(rs1), reg_name(rs2)),

        // Loads
        Instruction::Load { rd, rs1, imm } => format!("LOAD   {}, {}({})", reg_name(rd), imm, reg_name(rs1)),
        Instruction::LoadH { rd, rs1, imm } => format!("LOADH  {}, {}({})", reg_name(rd), imm, reg_name(rs1)),
        Instruction::LoadB { rd, rs1, imm } => format!("LOADB  {}, {}({})", reg_name(rd), imm, reg_name(rs1)),

        // Stores
        Instruction::Store { rs1, rs2, imm } => format!("STORE  {}, {}({})", reg_name(rs2), imm, reg_name(rs1)),
        Instruction::StoreH { rs1, rs2, imm } => format!("STOREH {}, {}({})", reg_name(rs2), imm, reg_name(rs1)),
        Instruction::StoreB { rs1, rs2, imm } => format!("STOREB {}, {}({})", reg_name(rs2), imm, reg_name(rs1)),

        // Branches
        Instruction::Beq { rs1, imm } => format!("BEQ    {}, {}", reg_name(rs1), imm),
        Instruction::Bne { rs1, imm } => format!("BNE    {}, {}", reg_name(rs1), imm),
        Instruction::Blt { rs1, imm } => format!("BLT    {}, {}", reg_name(rs1), imm),
        Instruction::Bgt { rs1, imm } => format!("BGT    {}, {}", reg_name(rs1), imm),
        Instruction::Ble { rs1, imm } => format!("BLE    {}, {}", reg_name(rs1), imm),
        Instruction::Bge { rs1, imm } => format!("BGE    {}, {}", reg_name(rs1), imm),

        // Jumps
        Instruction::Jump { imm } => format!("JUMP   {}", imm),
        Instruction::Jal { rd, imm } => format!("JAL    {}, {}", reg_name(rd), imm),
        Instruction::Jalr { rd, rs1, imm } => format!("JALR   {}, {}, {}", reg_name(rd), reg_name(rs1), imm),

        // Immediates
        Instruction::Loadi { rd, imm } => format!("LOADI  {}, {}", reg_name(rd), imm),
        Instruction::Lui { rd, imm } => format!("LUI    {}, {}", reg_name(rd), imm),
        Instruction::Auipc { rd, imm } => format!("AUIPC  {}, {}", reg_name(rd), imm),
        Instruction::Addi { rd, rs1, imm } => format!("ADDI   {}, {}, {}", reg_name(rd), reg_name(rs1), imm),
        Instruction::Subi { rd, rs1, imm } => format!("SUBI   {}, {}, {}", reg_name(rd), reg_name(rs1), imm),
        Instruction::Cmpi { rs1, imm } => format!("CMPI   {}, {}", reg_name(rs1), imm),

        // Floating point
        Instruction::Fadd { rd, rs1, rs2 } => format!("FADD   {}, {}, {}", reg_name(rd), reg_name(rs1), reg_name(rs2)),
        Instruction::Fsub { rd, rs1, rs2 } => format!("FSUB   {}, {}, {}", reg_name(rd), reg_name(rs1), reg_name(rs2)),
        Instruction::Fmul { rd, rs1, rs2 } => format!("FMUL   {}, {}, {}", reg_name(rd), reg_name(rs1), reg_name(rs2)),
        Instruction::Fdiv { rd, rs1, rs2 } => format!("FDIV   {}, {}, {}", reg_name(rd), reg_name(rs1), reg_name(rs2)),
        Instruction::Fsqrt { rd, rs1 } => format!("FSQRT  {}, {}", reg_name(rd), reg_name(rs1)),
        Instruction::Fneg { rd, rs1 } => format!("FNEG   {}, {}", reg_name(rd), reg_name(rs1)),
        Instruction::Fcmp { rs1, rs2 } => format!("FCMP   {}, {}", reg_name(rs1), reg_name(rs2)),
        Instruction::Fcvtif { rd, rs1 } => format!("FCVTIF {}, {}", reg_name(rd), reg_name(rs1)),
        Instruction::Fcvtfi { rd, rs1 } => format!("FCVTFI {}, {}", reg_name(rd), reg_name(rs1)),

        // System
        Instruction::Nop => "NOP".to_string(),
        Instruction::Halt => "HALT".to_string(),
        Instruction::IoRead { rd, rs1 } => format!("IORD   {}, {}", reg_name(rd), reg_name(rs1)),
        Instruction::IoWrite { rs1, rs2 } => format!("IOWR   {}, {}", reg_name(rs1), reg_name(rs2)),
        Instruction::Iret => "IRET".to_string(),
        Instruction::Ei => "EI".to_string(),
        Instruction::Di => "DI".to_string(),
        Instruction::Trap { rs1 } => format!("TRAP   {}", reg_name(rs1)),

        Instruction::Illegal { word } => format!("???    (raw: {})", word.to_i64()),
    }
}

pub fn show_disasm_view(ui: &mut egui::Ui, app: &mut DebuggerApp) {
    ui.heading("Disassembly");
    ui.separator();

    let current_pc = app.cpu.pc.to_i64();
    let num_words = app.program_words.len();

    let row_height = ui.text_style_height(&egui::TextStyle::Monospace) + 4.0;

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show_rows(ui, row_height, num_words, |ui, row_range| {
            for addr in row_range {
                let addr_i64 = addr as i64;
                let is_current = addr_i64 == current_pc;
                let has_breakpoint = app.breakpoints.contains(&addr_i64);

                let word = app.program_words[addr];
                let instr = decode::decode(word);
                let instr_text = format_instruction(&instr);

                ui.horizontal(|ui| {
                    // Breakpoint column - clickable dot
                    let bp_text = if has_breakpoint {
                        egui::RichText::new("\u{25cf}")
                            .color(egui::Color32::RED)
                            .family(egui::FontFamily::Monospace)
                    } else {
                        egui::RichText::new("\u{25cb}")
                            .color(egui::Color32::DARK_GRAY)
                            .family(egui::FontFamily::Monospace)
                    };
                    if ui.add(egui::Label::new(bp_text).sense(egui::Sense::click())).clicked() {
                        if has_breakpoint {
                            app.breakpoints.remove(&addr_i64);
                        } else {
                            app.breakpoints.insert(addr_i64);
                        }
                    }

                    // Address
                    let addr_text = egui::RichText::new(format!("{addr_i64:>6}"))
                        .family(egui::FontFamily::Monospace)
                        .color(egui::Color32::GRAY);
                    ui.label(addr_text);

                    // Instruction text
                    let text = egui::RichText::new(&instr_text)
                        .family(egui::FontFamily::Monospace);

                    if is_current {
                        let text = text
                            .color(egui::Color32::BLACK)
                            .background_color(egui::Color32::from_rgb(100, 200, 100));
                        ui.label(text);
                    } else if has_breakpoint {
                        let text = text.color(egui::Color32::from_rgb(255, 150, 150));
                        ui.label(text);
                    } else {
                        ui.label(text);
                    }
                });
            }
        });
}
