use trit_core::Word;
use processor::Instruction;
use processor::decode::encode;

use crate::AsmError;
use crate::lexer::tokenize;
use crate::parser::{parse, Statement, InstrNode, Operand};
use crate::labels::SymbolTable;
use crate::directives::{process_directive, DirectiveAction};

/// Result of assembling source text.
pub struct AssemblyResult {
    pub words: Vec<Word>,
    pub entry_point: i64,
    pub symbol_table: SymbolTable,
}

/// Assemble source text into words.
pub fn assemble(source: &str) -> Result<AssemblyResult, AsmError> {
    let tokens = tokenize(source)?;
    let statements = parse(&tokens)?;

    // Pass 1: build symbol table
    let mut symbols = SymbolTable::new();
    let mut address: i64 = 0;
    let mut entry_point: i64 = 0;
    let mut first_instruction = true;

    for stmt in &statements {
        match stmt {
            Statement::Label(name) => {
                symbols.define(name, address)?;
            }
            Statement::Instruction(node) => {
                if first_instruction {
                    entry_point = address;
                    first_instruction = false;
                }
                // Count how many words this instruction expands to
                address += instruction_word_count(node);
            }
            Statement::Directive(node) => {
                // Process directive for address tracking (pass 1 only needs sizes)
                match node.name.as_str() {
                    ".org" => {
                        if let Some(Operand::Immediate(addr)) = node.args.first() {
                            address = *addr;
                        }
                    }
                    ".word" => {
                        address += 1;
                    }
                    ".ascii" => {
                        if let Some(s) = &node.string_arg {
                            address += s.len() as i64;
                        }
                    }
                    ".text" | ".data" => {
                        // Section switch, no address change
                    }
                    _ => {} // Unknown directives handled in pass 2
                }
            }
        }
    }

    // Pass 2: encode
    let mut output: Vec<(i64, Word)> = Vec::new();
    let mut address: i64 = 0;

    for stmt in &statements {
        match stmt {
            Statement::Label(_) => {
                // Already handled in pass 1
            }
            Statement::Instruction(node) => {
                let words = encode_instruction(node, address, &symbols)?;
                for (i, word) in words.iter().enumerate() {
                    output.push((address + i as i64, *word));
                }
                address += words.len() as i64;
            }
            Statement::Directive(node) => {
                let action = process_directive(node, &symbols)?;
                match action {
                    DirectiveAction::SetOrigin(addr) => {
                        address = addr;
                    }
                    DirectiveAction::SetSection(_) => {
                        // Section tracking (no effect on output layout here)
                    }
                    DirectiveAction::EmitWord(val) => {
                        output.push((address, Word::from_i64(val)));
                        address += 1;
                    }
                    DirectiveAction::EmitBytes(bytes) => {
                        for b in bytes {
                            output.push((address, Word::from_i64(b)));
                            address += 1;
                        }
                    }
                }
            }
        }
    }

    // Build a contiguous word vector
    if output.is_empty() {
        return Ok(AssemblyResult {
            words: Vec::new(),
            entry_point: 0,
            symbol_table: symbols,
        });
    }

    let min_addr = output.iter().map(|(a, _)| *a).min().unwrap();
    let max_addr = output.iter().map(|(a, _)| *a).max().unwrap();
    let size = (max_addr - min_addr + 1) as usize;
    let mut words = vec![Word::ZERO; size];

    for (addr, word) in &output {
        let idx = (*addr - min_addr) as usize;
        words[idx] = *word;
    }

    Ok(AssemblyResult {
        words,
        entry_point: if entry_point >= min_addr {
            entry_point - min_addr
        } else {
            entry_point
        },
        symbol_table: symbols,
    })
}

/// Count how many words an instruction will expand to (for pseudo-instructions).
fn instruction_word_count(node: &InstrNode) -> i64 {
    match node.mnemonic.as_str() {
        "LI" => {
            // Check if the immediate fits in 16 trits
            if node.operands.len() >= 2 {
                if let Operand::Immediate(val) = &node.operands[1] {
                    if fits_in_trits(*val, 16) {
                        return 1;
                    } else {
                        return 2; // LUI + ADDI
                    }
                }
            }
            // If label ref, assume it fits in 1 for now (LOADI)
            1
        }
        "MOV" | "RET" | "CALL" => 1,
        _ => 1,
    }
}

/// Check if a value fits in `width` balanced ternary trits.
fn fits_in_trits(val: i64, width: usize) -> bool {
    let max = (3i64.pow(width as u32) - 1) / 2;
    val >= -max && val <= max
}

/// Resolve an operand to an immediate value.
fn resolve_operand(
    op: &Operand,
    symbols: &SymbolTable,
    line: usize,
) -> Result<i64, AsmError> {
    match op {
        Operand::Immediate(n) => Ok(*n),
        Operand::LabelRef(name) => symbols
            .resolve(name)
            .ok_or_else(|| AsmError::new(format!("undefined label: '{name}'"), Some(line))),
        Operand::Register(_) => Err(AsmError::new(
            "expected immediate or label, got register",
            Some(line),
        )),
    }
}

/// Get register index from an operand.
fn expect_register(op: &Operand, line: usize) -> Result<u8, AsmError> {
    match op {
        Operand::Register(r) => Ok(*r),
        _ => Err(AsmError::new("expected register", Some(line))),
    }
}

/// Encode a single instruction (possibly expanding pseudo-instructions) into words.
fn encode_instruction(
    node: &InstrNode,
    address: i64,
    symbols: &SymbolTable,
) -> Result<Vec<Word>, AsmError> {
    let line = node.line;
    let ops = &node.operands;

    match node.mnemonic.as_str() {
        // Pseudo-instructions
        "LI" => encode_li(ops, address, symbols, line),
        "MOV" => encode_mov(ops, line),
        "RET" => Ok(vec![encode(&Instruction::Jalr { rd: 0, rs1: 1, imm: 0 })]),
        "CALL" => encode_call(ops, address, symbols, line),

        // R-type (3 registers: rd, rs1, rs2)
        "ADD" => encode_rrr(ops, line, |rd, rs1, rs2| Instruction::Add { rd, rs1, rs2 }),
        "SUB" => encode_rrr(ops, line, |rd, rs1, rs2| Instruction::Sub { rd, rs1, rs2 }),
        "MUL" => encode_rrr(ops, line, |rd, rs1, rs2| Instruction::Mul { rd, rs1, rs2 }),
        "MULH" => encode_rrr(ops, line, |rd, rs1, rs2| Instruction::Mulh { rd, rs1, rs2 }),
        "DIV" => encode_rrr(ops, line, |rd, rs1, rs2| Instruction::Div { rd, rs1, rs2 }),
        "MOD" => encode_rrr(ops, line, |rd, rs1, rs2| Instruction::Mod { rd, rs1, rs2 }),
        "TMIN" => encode_rrr(ops, line, |rd, rs1, rs2| Instruction::TMin { rd, rs1, rs2 }),
        "TMAX" => encode_rrr(ops, line, |rd, rs1, rs2| Instruction::TMax { rd, rs1, rs2 }),
        "TCONS" => encode_rrr(ops, line, |rd, rs1, rs2| Instruction::TCons { rd, rs1, rs2 }),
        "TANY" => encode_rrr(ops, line, |rd, rs1, rs2| Instruction::TAny { rd, rs1, rs2 }),
        "TSUM" => encode_rrr(ops, line, |rd, rs1, rs2| Instruction::TSum { rd, rs1, rs2 }),
        "TMUL" => encode_rrr(ops, line, |rd, rs1, rs2| Instruction::TMul { rd, rs1, rs2 }),
        "SHL" => encode_rrr(ops, line, |rd, rs1, rs2| Instruction::Shl { rd, rs1, rs2 }),
        "SHR" => encode_rrr(ops, line, |rd, rs1, rs2| Instruction::Shr { rd, rs1, rs2 }),
        "SHRL" => encode_rrr(ops, line, |rd, rs1, rs2| Instruction::Shrl { rd, rs1, rs2 }),
        "ROTL" => encode_rrr(ops, line, |rd, rs1, rs2| Instruction::Rotl { rd, rs1, rs2 }),
        "ROTR" => encode_rrr(ops, line, |rd, rs1, rs2| Instruction::Rotr { rd, rs1, rs2 }),

        // R-type (2 registers: rd, rs1)
        "NEG" => encode_rr(ops, line, |rd, rs1| Instruction::Neg { rd, rs1 }),
        "ABS" => encode_rr(ops, line, |rd, rs1| Instruction::Abs { rd, rs1 }),
        "TNOT" => encode_rr(ops, line, |rd, rs1| Instruction::TNot { rd, rs1 }),
        "TSHIFT" => encode_rr(ops, line, |rd, rs1| Instruction::TShift { rd, rs1 }),
        "TINV" => encode_rr(ops, line, |rd, rs1| Instruction::TInv { rd, rs1 }),

        // CMP (2 registers: rs1, rs2)
        "CMP" => {
            expect_n_operands(ops, 2, "CMP", line)?;
            let rs1 = expect_register(&ops[0], line)?;
            let rs2 = expect_register(&ops[1], line)?;
            Ok(vec![encode(&Instruction::Cmp { rs1, rs2 })])
        }

        // I-type: rd, imm
        "LOADI" => {
            expect_n_operands(ops, 2, "LOADI", line)?;
            let rd = expect_register(&ops[0], line)?;
            let imm = resolve_operand(&ops[1], symbols, line)? as i32;
            Ok(vec![encode(&Instruction::Loadi { rd, imm })])
        }
        "LUI" => {
            expect_n_operands(ops, 2, "LUI", line)?;
            let rd = expect_register(&ops[0], line)?;
            let imm = resolve_operand(&ops[1], symbols, line)? as i32;
            Ok(vec![encode(&Instruction::Lui { rd, imm })])
        }
        "AUIPC" => {
            expect_n_operands(ops, 2, "AUIPC", line)?;
            let rd = expect_register(&ops[0], line)?;
            let imm = resolve_operand(&ops[1], symbols, line)? as i32;
            Ok(vec![encode(&Instruction::Auipc { rd, imm })])
        }

        // I-type: rd, rs1, imm
        "ADDI" => {
            expect_n_operands(ops, 3, "ADDI", line)?;
            let rd = expect_register(&ops[0], line)?;
            let rs1 = expect_register(&ops[1], line)?;
            let imm = resolve_operand(&ops[2], symbols, line)? as i32;
            Ok(vec![encode(&Instruction::Addi { rd, rs1, imm })])
        }
        "SUBI" => {
            expect_n_operands(ops, 3, "SUBI", line)?;
            let rd = expect_register(&ops[0], line)?;
            let rs1 = expect_register(&ops[1], line)?;
            let imm = resolve_operand(&ops[2], symbols, line)? as i32;
            Ok(vec![encode(&Instruction::Subi { rd, rs1, imm })])
        }

        // CMPI: rs1, imm
        "CMPI" => {
            expect_n_operands(ops, 2, "CMPI", line)?;
            let rs1 = expect_register(&ops[0], line)?;
            let imm = resolve_operand(&ops[1], symbols, line)? as i32;
            Ok(vec![encode(&Instruction::Cmpi { rs1, imm })])
        }

        // Load: rd, rs1, imm
        "LOAD" => encode_rri(ops, symbols, line, "LOAD", |rd, rs1, imm| Instruction::Load { rd, rs1, imm }),
        "LOADH" => encode_rri(ops, symbols, line, "LOADH", |rd, rs1, imm| Instruction::LoadH { rd, rs1, imm }),
        "LOADB" => encode_rri(ops, symbols, line, "LOADB", |rd, rs1, imm| Instruction::LoadB { rd, rs1, imm }),

        // Store: rs1, rs2, imm
        "STORE" => {
            expect_n_operands(ops, 3, "STORE", line)?;
            let rs1 = expect_register(&ops[0], line)?;
            let rs2 = expect_register(&ops[1], line)?;
            let imm = resolve_operand(&ops[2], symbols, line)? as i32;
            Ok(vec![encode(&Instruction::Store { rs1, rs2, imm })])
        }
        "STOREH" => {
            expect_n_operands(ops, 3, "STOREH", line)?;
            let rs1 = expect_register(&ops[0], line)?;
            let rs2 = expect_register(&ops[1], line)?;
            let imm = resolve_operand(&ops[2], symbols, line)? as i32;
            Ok(vec![encode(&Instruction::StoreH { rs1, rs2, imm })])
        }
        "STOREB" => {
            expect_n_operands(ops, 3, "STOREB", line)?;
            let rs1 = expect_register(&ops[0], line)?;
            let rs2 = expect_register(&ops[1], line)?;
            let imm = resolve_operand(&ops[2], symbols, line)? as i32;
            Ok(vec![encode(&Instruction::StoreB { rs1, rs2, imm })])
        }

        // Branches: rs1, imm_or_label
        "BEQ" => encode_branch(ops, address, symbols, line, |rs1, imm| Instruction::Beq { rs1, imm }),
        "BNE" => encode_branch(ops, address, symbols, line, |rs1, imm| Instruction::Bne { rs1, imm }),
        "BLT" => encode_branch(ops, address, symbols, line, |rs1, imm| Instruction::Blt { rs1, imm }),
        "BGT" => encode_branch(ops, address, symbols, line, |rs1, imm| Instruction::Bgt { rs1, imm }),
        "BLE" => encode_branch(ops, address, symbols, line, |rs1, imm| Instruction::Ble { rs1, imm }),
        "BGE" => encode_branch(ops, address, symbols, line, |rs1, imm| Instruction::Bge { rs1, imm }),

        // Jumps
        "JUMP" => {
            expect_n_operands(ops, 1, "JUMP", line)?;
            let imm = resolve_branch_target(&ops[0], address, symbols, line)? as i32;
            Ok(vec![encode(&Instruction::Jump { imm })])
        }
        "JAL" => {
            expect_n_operands(ops, 2, "JAL", line)?;
            let rd = expect_register(&ops[0], line)?;
            let imm = resolve_branch_target(&ops[1], address, symbols, line)? as i32;
            Ok(vec![encode(&Instruction::Jal { rd, imm })])
        }
        "JALR" => {
            expect_n_operands(ops, 3, "JALR", line)?;
            let rd = expect_register(&ops[0], line)?;
            let rs1 = expect_register(&ops[1], line)?;
            let imm = resolve_operand(&ops[2], symbols, line)? as i32;
            Ok(vec![encode(&Instruction::Jalr { rd, rs1, imm })])
        }

        // Floating point (R-type, 3 registers: rd, rs1, rs2)
        "FADD" => encode_rrr(ops, line, |rd, rs1, rs2| Instruction::Fadd { rd, rs1, rs2 }),
        "FSUB" => encode_rrr(ops, line, |rd, rs1, rs2| Instruction::Fsub { rd, rs1, rs2 }),
        "FMUL" => encode_rrr(ops, line, |rd, rs1, rs2| Instruction::Fmul { rd, rs1, rs2 }),
        "FDIV" => encode_rrr(ops, line, |rd, rs1, rs2| Instruction::Fdiv { rd, rs1, rs2 }),

        // Floating point (R-type, 2 registers: rd, rs1)
        "FSQRT" => encode_rr(ops, line, |rd, rs1| Instruction::Fsqrt { rd, rs1 }),
        "FNEG" => encode_rr(ops, line, |rd, rs1| Instruction::Fneg { rd, rs1 }),
        "FCVTIF" => encode_rr(ops, line, |rd, rs1| Instruction::Fcvtif { rd, rs1 }),
        "FCVTFI" => encode_rr(ops, line, |rd, rs1| Instruction::Fcvtfi { rd, rs1 }),

        // FCMP (2 registers: rs1, rs2)
        "FCMP" => {
            expect_n_operands(ops, 2, "FCMP", line)?;
            let rs1 = expect_register(&ops[0], line)?;
            let rs2 = expect_register(&ops[1], line)?;
            Ok(vec![encode(&Instruction::Fcmp { rs1, rs2 })])
        }

        // System
        "NOP" => {
            expect_n_operands(ops, 0, "NOP", line)?;
            Ok(vec![encode(&Instruction::Nop)])
        }
        "HALT" => {
            expect_n_operands(ops, 0, "HALT", line)?;
            Ok(vec![encode(&Instruction::Halt)])
        }
        "IOREAD" => {
            expect_n_operands(ops, 2, "IOREAD", line)?;
            let rd = expect_register(&ops[0], line)?;
            let rs1 = expect_register(&ops[1], line)?;
            Ok(vec![encode(&Instruction::IoRead { rd, rs1 })])
        }
        "IOWRITE" => {
            expect_n_operands(ops, 2, "IOWRITE", line)?;
            let rs1 = expect_register(&ops[0], line)?;
            let rs2 = expect_register(&ops[1], line)?;
            Ok(vec![encode(&Instruction::IoWrite { rs1, rs2 })])
        }
        "IRET" => {
            expect_n_operands(ops, 0, "IRET", line)?;
            Ok(vec![encode(&Instruction::Iret)])
        }
        "EI" => {
            expect_n_operands(ops, 0, "EI", line)?;
            Ok(vec![encode(&Instruction::Ei)])
        }
        "DI" => {
            expect_n_operands(ops, 0, "DI", line)?;
            Ok(vec![encode(&Instruction::Di)])
        }
        "TRAP" => {
            expect_n_operands(ops, 1, "TRAP", line)?;
            let rs1 = expect_register(&ops[0], line)?;
            Ok(vec![encode(&Instruction::Trap { rs1 })])
        }

        other => Err(AsmError::new(
            format!("unknown instruction: '{other}'"),
            Some(line),
        )),
    }
}

fn expect_n_operands(ops: &[Operand], n: usize, mnemonic: &str, line: usize) -> Result<(), AsmError> {
    if ops.len() != n {
        return Err(AsmError::new(
            format!("{mnemonic} expects {n} operands, got {}", ops.len()),
            Some(line),
        ));
    }
    Ok(())
}

fn encode_rrr(
    ops: &[Operand],
    line: usize,
    make: impl FnOnce(u8, u8, u8) -> Instruction,
) -> Result<Vec<Word>, AsmError> {
    expect_n_operands(ops, 3, "R-type", line)?;
    let rd = expect_register(&ops[0], line)?;
    let rs1 = expect_register(&ops[1], line)?;
    let rs2 = expect_register(&ops[2], line)?;
    Ok(vec![encode(&make(rd, rs1, rs2))])
}

fn encode_rr(
    ops: &[Operand],
    line: usize,
    make: impl FnOnce(u8, u8) -> Instruction,
) -> Result<Vec<Word>, AsmError> {
    expect_n_operands(ops, 2, "R2-type", line)?;
    let rd = expect_register(&ops[0], line)?;
    let rs1 = expect_register(&ops[1], line)?;
    Ok(vec![encode(&make(rd, rs1))])
}

fn encode_rri(
    ops: &[Operand],
    symbols: &SymbolTable,
    line: usize,
    mnemonic: &str,
    make: impl FnOnce(u8, u8, i32) -> Instruction,
) -> Result<Vec<Word>, AsmError> {
    expect_n_operands(ops, 3, mnemonic, line)?;
    let rd = expect_register(&ops[0], line)?;
    let rs1 = expect_register(&ops[1], line)?;
    let imm = resolve_operand(&ops[2], symbols, line)? as i32;
    Ok(vec![encode(&make(rd, rs1, imm))])
}

/// Resolve a branch/jump target. If it's a label, compute offset = label_addr - current_addr.
/// If it's an immediate, use it directly.
fn resolve_branch_target(
    op: &Operand,
    current_address: i64,
    symbols: &SymbolTable,
    line: usize,
) -> Result<i64, AsmError> {
    match op {
        Operand::Immediate(n) => Ok(*n),
        Operand::LabelRef(name) => {
            let target = symbols
                .resolve(name)
                .ok_or_else(|| AsmError::new(format!("undefined label: '{name}'"), Some(line)))?;
            Ok(target - current_address)
        }
        Operand::Register(_) => Err(AsmError::new(
            "expected immediate or label for branch target",
            Some(line),
        )),
    }
}

fn encode_branch(
    ops: &[Operand],
    address: i64,
    symbols: &SymbolTable,
    line: usize,
    make: impl FnOnce(u8, i32) -> Instruction,
) -> Result<Vec<Word>, AsmError> {
    expect_n_operands(ops, 2, "branch", line)?;
    let rs1 = expect_register(&ops[0], line)?;
    let imm = resolve_branch_target(&ops[1], address, symbols, line)? as i32;
    Ok(vec![encode(&make(rs1, imm))])
}

fn encode_li(
    ops: &[Operand],
    _address: i64,
    symbols: &SymbolTable,
    line: usize,
) -> Result<Vec<Word>, AsmError> {
    expect_n_operands(ops, 2, "LI", line)?;
    let rd = expect_register(&ops[0], line)?;
    let val = resolve_operand(&ops[1], symbols, line)?;

    if fits_in_trits(val, 16) {
        Ok(vec![encode(&Instruction::Loadi { rd, imm: val as i32 })])
    } else {
        // Split: LUI rd, upper + ADDI rd, rd, lower
        // LUI places imm << 11, so upper = value with lower 11 trits stripped
        // We need to decompose val into upper * 3^11 + lower
        let base = 3i64.pow(11);
        // Balanced ternary decomposition
        let mut lower = val % base;
        // Normalize lower into balanced range
        let half = (base - 1) / 2;
        if lower > half {
            lower -= base;
        } else if lower < -half {
            lower += base;
        }
        let upper = (val - lower) / base;

        Ok(vec![
            encode(&Instruction::Lui { rd, imm: upper as i32 }),
            encode(&Instruction::Addi { rd, rs1: rd, imm: lower as i32 }),
        ])
    }
}

fn encode_mov(ops: &[Operand], line: usize) -> Result<Vec<Word>, AsmError> {
    expect_n_operands(ops, 2, "MOV", line)?;
    let rd = expect_register(&ops[0], line)?;
    let rs = expect_register(&ops[1], line)?;
    // MOV rd, rs -> ADD rd, rs, R0
    Ok(vec![encode(&Instruction::Add { rd, rs1: rs, rs2: 0 })])
}

fn encode_call(
    ops: &[Operand],
    address: i64,
    symbols: &SymbolTable,
    line: usize,
) -> Result<Vec<Word>, AsmError> {
    expect_n_operands(ops, 1, "CALL", line)?;
    let imm = resolve_branch_target(&ops[0], address, symbols, line)? as i32;
    // CALL label -> JAL R1, label
    Ok(vec![encode(&Instruction::Jal { rd: 1, imm })])
}

#[cfg(test)]
mod tests {
    use super::*;
    use processor::Cpu;
    use processor::cpu::DEFAULT_MEMORY_SIZE;

    #[test]
    fn test_simple_program() {
        let source = "LOADI R4, 5\nLOADI R5, 3\nADD R6, R4, R5\nHALT";
        let result = assemble(source).unwrap();
        assert_eq!(result.words.len(), 4);
    }

    #[test]
    fn test_label_resolution() {
        let source = "\
            BEQ R0, end\n\
            LOADI R4, 99\n\
            end: HALT\n";
        let result = assemble(source).unwrap();
        // BEQ is at address 0, end is at address 2
        // offset = 2 - 0 = 2
        // Decode the first word and check
        let instr = processor::decode::decode(result.words[0]);
        match instr {
            Instruction::Beq { rs1: 0, imm: 2 } => {} // correct
            other => panic!("expected BEQ R0, 2 but got {:?}", other),
        }
    }

    #[test]
    fn test_directives() {
        let source = "\
            .org 0\n\
            HALT\n\
            .org 5\n\
            .word 42\n\
            .ascii \"Hi\"\n";
        let result = assemble(source).unwrap();
        // Address 0: HALT
        // Address 5: word 42
        // Address 6: 'H' = 72
        // Address 7: 'i' = 105
        // Total span: 0..7 = 8 words
        assert_eq!(result.words.len(), 8);
        assert_eq!(result.words[5].to_i64(), 42);
        assert_eq!(result.words[6].to_i64(), 72);  // 'H'
        assert_eq!(result.words[7].to_i64(), 105); // 'i'
    }

    #[test]
    fn test_pseudo_li_small() {
        let source = "LI R4, 42\nHALT";
        let result = assemble(source).unwrap();
        // 42 fits in 16 trits, so just LOADI
        assert_eq!(result.words.len(), 2);
        let instr = processor::decode::decode(result.words[0]);
        assert_eq!(instr, Instruction::Loadi { rd: 4, imm: 42 });
    }

    #[test]
    fn test_pseudo_mov() {
        let source = "MOV R5, R4\nHALT";
        let result = assemble(source).unwrap();
        assert_eq!(result.words.len(), 2);
        let instr = processor::decode::decode(result.words[0]);
        assert_eq!(instr, Instruction::Add { rd: 5, rs1: 4, rs2: 0 });
    }

    #[test]
    fn test_pseudo_ret() {
        let source = "RET\nHALT";
        let result = assemble(source).unwrap();
        let instr = processor::decode::decode(result.words[0]);
        assert_eq!(instr, Instruction::Jalr { rd: 0, rs1: 1, imm: 0 });
    }

    #[test]
    fn test_pseudo_call() {
        let source = "\
            CALL target\n\
            HALT\n\
            target: HALT\n";
        let result = assemble(source).unwrap();
        let instr = processor::decode::decode(result.words[0]);
        // CALL at addr 0, target at addr 2, offset = 2
        assert_eq!(instr, Instruction::Jal { rd: 1, imm: 2 });
    }

    #[test]
    fn test_integration_addition() {
        let source = "\
            LOADI R4, 5\n\
            LOADI R5, 3\n\
            ADD R6, R4, R5\n\
            HALT\n";
        let result = assemble(source).unwrap();

        let mut cpu = Cpu::new(DEFAULT_MEMORY_SIZE);
        cpu.load_program(&result.words);
        cpu.run().unwrap();

        assert_eq!(cpu.read_reg(6).to_i64(), 8, "R6 should be 5 + 3 = 8");
    }

    #[test]
    fn test_integration_fibonacci() {
        let source = "\
            LOADI R4, 1\n\
            LOADI R5, 1\n\
            LOADI R6, 8\n\
            loop: ADD R7, R4, R5\n\
            ADD R4, R0, R5\n\
            ADD R5, R0, R7\n\
            ADDI R6, R6, -1\n\
            CMPI R6, 0\n\
            BNE R0, loop\n\
            HALT\n";
        let result = assemble(source).unwrap();

        let mut cpu = Cpu::new(DEFAULT_MEMORY_SIZE);
        cpu.load_program(&result.words);
        cpu.run().unwrap();

        assert_eq!(cpu.read_reg(5).to_i64(), 55, "R5 should contain fib(10) = 55");
    }

    #[test]
    fn test_store_and_load() {
        let source = "\
            LOADI R4, 42\n\
            STORE R0, R4, 100\n\
            LOAD R5, R0, 100\n\
            HALT\n";
        let result = assemble(source).unwrap();

        let mut cpu = Cpu::new(DEFAULT_MEMORY_SIZE);
        cpu.load_program(&result.words);
        cpu.run().unwrap();

        assert_eq!(cpu.read_reg(5).to_i64(), 42);
    }

    #[test]
    fn test_comments_and_labels() {
        let source = "\
            ; This is a comment\n\
            .text\n\
            start: ; label on its own line-ish\n\
                LOADI R4, 10    ; load 10\n\
                LOADI R5, 20    ; load 20\n\
                ADD R6, R4, R5  ; add them\n\
                HALT\n";
        let result = assemble(source).unwrap();

        let mut cpu = Cpu::new(DEFAULT_MEMORY_SIZE);
        cpu.load_program(&result.words);
        cpu.run().unwrap();

        assert_eq!(cpu.read_reg(6).to_i64(), 30);
    }

    #[test]
    fn test_register_aliases() {
        let source = "\
            LOADI RA, 42\n\
            ADD SP, RA, ZERO\n\
            HALT\n";
        let result = assemble(source).unwrap();

        let mut cpu = Cpu::new(DEFAULT_MEMORY_SIZE);
        cpu.load_program(&result.words);
        cpu.run().unwrap();

        assert_eq!(cpu.read_reg(1).to_i64(), 42); // RA = R1
        assert_eq!(cpu.read_reg(2).to_i64(), 42); // SP = R2
    }

    #[test]
    fn test_backward_branch() {
        // Count down from 3 to 0
        let source = "\
            LOADI R4, 3\n\
            loop: ADDI R4, R4, -1\n\
            CMPI R4, 0\n\
            BNE R0, loop\n\
            HALT\n";
        let result = assemble(source).unwrap();

        let mut cpu = Cpu::new(DEFAULT_MEMORY_SIZE);
        cpu.load_program(&result.words);
        cpu.run().unwrap();

        assert_eq!(cpu.read_reg(4).to_i64(), 0);
    }

    #[test]
    fn test_ternary_literal() {
        // 0tPPP = 1*9 + 1*3 + 1 = 13
        let source = "LOADI R4, 0tPPP\nHALT";
        let result = assemble(source).unwrap();

        let mut cpu = Cpu::new(DEFAULT_MEMORY_SIZE);
        cpu.load_program(&result.words);
        cpu.run().unwrap();

        assert_eq!(cpu.read_reg(4).to_i64(), 13);
    }

    #[test]
    fn test_hex_literal() {
        let source = "LOADI R4, 0x1A\nHALT";
        let result = assemble(source).unwrap();

        let mut cpu = Cpu::new(DEFAULT_MEMORY_SIZE);
        cpu.load_program(&result.words);
        cpu.run().unwrap();

        assert_eq!(cpu.read_reg(4).to_i64(), 26); // 0x1A = 26
    }
}
