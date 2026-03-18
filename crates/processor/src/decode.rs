use trit_core::{Trit, Word};
use crate::instruction::Instruction;

// ============================================================
// Opcode encoding constants
// ============================================================
// The opcode occupies trits 22-26 (the top 5 trits of the 27-trit word).
// The top 2 trits (24-26..wait, let me be precise):
// Opcode = trits 22..26 (5 trits). MST of opcode = trit 26.
// "Top 2 trits of opcode" = trits 25-26, which select the category.
// "Lower 3 trits of opcode" = trits 22-24, sub-category.

// Trit values for encoding: N=-1, Z=0, P=1
// We use (i8, i8) tuples for the 2-trit category codes.

// Category (trits 25-26 of word, i.e., trits 3-4 of the 5-trit opcode):
// NN => Integer ALU (R-type)
// NZ => Ternary Logic (R-type)
// NP => Shifts (R-type)
// ZN => Loads (I-type)
// ZZ => Stores (S-type)
// ZP => Branches (I-type)
// PN => Jumps (J-type / I-type for JALR)
// PZ => Immediates (I-type)
// PP => FP + System (R-type)

// For func field in R-type instructions (trits 8-12, 5 trits):
// We assign specific values using the 5-trit balanced ternary integer.
// Range of 5 trits: -121 to +121 (3^5-1)/2.
// We'll use small values for simplicity.

// ============================================================
// Func codes for R-type categories (5-trit field, trits 8-12)
// Encoded as i8 for the balanced ternary value
// ============================================================

// Integer ALU func codes
const FUNC_ADD: i8 = 0;
const FUNC_SUB: i8 = 1;
const FUNC_MUL: i8 = 2;
const FUNC_DIV: i8 = 3;
const FUNC_MOD: i8 = 4;
const FUNC_NEG: i8 = 5;
const FUNC_CMP: i8 = 6;
const FUNC_MULH: i8 = 7;
const FUNC_ABS: i8 = 8;

// Ternary logic func codes
const FUNC_TMIN: i8 = 0;
const FUNC_TMAX: i8 = 1;
const FUNC_TCONS: i8 = 2;
const FUNC_TANY: i8 = 3;
const FUNC_TSUM: i8 = 4;
const FUNC_TMUL: i8 = 5;
const FUNC_TNOT: i8 = 6;
const FUNC_TSHIFT: i8 = 7;
const FUNC_TINV: i8 = 8;

// Shift func codes
const FUNC_SHL: i8 = 0;
const FUNC_SHR: i8 = 1;
const FUNC_SHRL: i8 = 2;
const FUNC_ROTL: i8 = 3;
const FUNC_ROTR: i8 = 4;

// Sub-opcode (lower 3 trits of opcode, trits 22-24) for disambiguation within category
// For most categories, we use ZZZ (0) for the main group.
// For loads: ZZZ=Load, ZZP=LoadH, ZZN=LoadB (using trit 22)
// For stores: ZZZ=Store, ZZP=StoreH, ZZN=StoreB
// For branches: lower 3 trits distinguish branch type
const SUB_BEQ: i8 = 0;
const SUB_BNE: i8 = 1;
const SUB_BLT: i8 = -1;
const SUB_BGT: i8 = 2;
const SUB_BLE: i8 = -2;
const SUB_BGE: i8 = 3;

// For jumps: ZZZ=JUMP(J-type), ZZP=JAL(J-type), ZZN=JALR(I-type)
const SUB_JUMP: i8 = 0;
const SUB_JAL: i8 = 1;
const SUB_JALR: i8 = -1;

// For immediates: ZZZ=LOADI, ZZP=LUI, ZZN=AUIPC, ZPN=ADDI, ZPP=CMPI
const SUB_LOADI: i8 = 0;
const SUB_LUI: i8 = 1;
const SUB_AUIPC: i8 = -1;
const SUB_ADDI: i8 = 2;
const SUB_SUBI: i8 = 3;
const SUB_CMPI: i8 = -2;

// For loads: ZZZ=Load, ZZP=LoadH, ZZN=LoadB
const SUB_LOAD: i8 = 0;
const SUB_LOADH: i8 = 1;
const SUB_LOADB: i8 = -1;

// For stores
const SUB_STORE: i8 = 0;
const SUB_STOREH: i8 = 1;
const SUB_STOREB: i8 = -1;

// System func codes (PP category)
const FUNC_NOP: i8 = 0;
const FUNC_HALT: i8 = 1;
const FUNC_IOREAD: i8 = 2;
const FUNC_IOWRITE: i8 = 3;

// Floating-point func codes (PP category)
const FUNC_FADD: i8 = 10;
const FUNC_FSUB: i8 = 11;
const FUNC_FMUL: i8 = 12;
const FUNC_FDIV: i8 = 13;
const FUNC_FSQRT: i8 = 14;
const FUNC_FNEG: i8 = 15;
const FUNC_FCMP: i8 = 16;
const FUNC_FCVTIF: i8 = 17;
const FUNC_FCVTFI: i8 = 18;

// Interrupt func codes (PP category)
const FUNC_IRET: i8 = 20;
const FUNC_EI: i8 = 21;
const FUNC_DI: i8 = 22;
const FUNC_TRAP: i8 = 23;

// ============================================================
// Helper functions
// ============================================================

/// Decode a 3-trit register field starting at `start_trit`.
/// Returns register index 0..26 (balanced value -13..+13, mapped by adding 13).
pub fn decode_register(w: Word, start_trit: usize) -> u8 {
    let extracted = w.extract_trits(start_trit, 3);
    // In balanced ternary, the value is correct as-is since Z trits above don't affect it.
    // However, we need to interpret 3 trits as a signed value in range -13..+13.
    // extract_trits gives us the 3 trits at positions 0-2, with upper trits = Z.
    // to_i64() already gives the correct signed value.
    let val = extracted.to_i64() as i32;
    (val + 13) as u8
}

/// Decode an immediate field of `width` trits starting at `start_trit`.
/// In balanced ternary, the extracted value is already correctly signed
/// (Z padding above doesn't change the value).
pub fn decode_immediate(w: Word, start_trit: usize, width: usize) -> i32 {
    let extracted = w.extract_trits(start_trit, width);
    extracted.to_i64() as i32
}

/// Encode a register index (0..26) into 3 trits as a balanced ternary value.
fn encode_register(idx: u8) -> Word {
    Word::from_i64((idx as i64) - 13)
}

/// Encode an immediate value into `width` trits (truncated).
fn encode_immediate(val: i32, width: usize) -> Word {
    let w = Word::from_i64(val as i64);
    w.extract_trits(0, width)
}

/// Place `count` trits from `src` (starting at src position 0) into a word at position `start`.
fn place_trits(dest: Word, src: Word, start: usize, count: usize) -> Word {
    let mut result = dest;
    for i in 0..count {
        result = result.set_trit(start + i, src.get_trit(i));
    }
    result
}

/// Encode opcode category (2 trits at positions 25-26) and sub-opcode (3 trits at positions 22-24).
fn encode_opcode(cat_hi: Trit, cat_lo: Trit, sub: i8) -> Word {
    let mut w = Word::ZERO;
    w = w.set_trit(26, cat_hi);
    w = w.set_trit(25, cat_lo);
    let sub_word = Word::from_i64(sub as i64);
    for i in 0..3 {
        w = w.set_trit(22 + i, sub_word.get_trit(i));
    }
    w
}

/// Get the category (top 2 trit values) from the opcode.
fn get_category(w: Word) -> (Trit, Trit) {
    (w.get_trit(26), w.get_trit(25))
}

/// Get the sub-opcode value (3 trits at positions 22-24) as i8.
fn get_sub_opcode(w: Word) -> i8 {
    let extracted = w.extract_trits(22, 3);
    extracted.sign_extend(3).to_i64() as i8
}

/// Get the func field (5 trits at positions 8-12) as i8.
fn get_func(w: Word) -> i8 {
    let extracted = w.extract_trits(8, 5);
    extracted.sign_extend(5).to_i64() as i8
}

// ============================================================
// Decode
// ============================================================

/// Decode a 27-trit word into an Instruction.
pub fn decode(word: Word) -> Instruction {
    let cat = get_category(word);
    let sub = get_sub_opcode(word);

    match cat {
        // NN: Integer ALU (R-type)
        (Trit::N, Trit::N) => decode_alu_r(word),
        // NZ: Ternary Logic (R-type)
        (Trit::N, Trit::Z) => decode_logic_r(word),
        // NP: Shifts (R-type)
        (Trit::N, Trit::P) => decode_shift_r(word),
        // ZN: Loads (I-type)
        (Trit::Z, Trit::N) => decode_load(word, sub),
        // ZZ: Stores (S-type)
        (Trit::Z, Trit::Z) => decode_store(word, sub),
        // ZP: Branches (I-type)
        (Trit::Z, Trit::P) => decode_branch(word, sub),
        // PN: Jumps
        (Trit::P, Trit::N) => decode_jump(word, sub),
        // PZ: Immediates (I-type)
        (Trit::P, Trit::Z) => decode_imm(word, sub),
        // PP: System (R-type)
        (Trit::P, Trit::P) => decode_system(word),
    }
}

fn decode_alu_r(w: Word) -> Instruction {
    let rd = decode_register(w, 19);
    let rs1 = decode_register(w, 16);
    let rs2 = decode_register(w, 13);
    let func = get_func(w);

    match func {
        FUNC_ADD => Instruction::Add { rd, rs1, rs2 },
        FUNC_SUB => Instruction::Sub { rd, rs1, rs2 },
        FUNC_MUL => Instruction::Mul { rd, rs1, rs2 },
        FUNC_DIV => Instruction::Div { rd, rs1, rs2 },
        FUNC_MOD => Instruction::Mod { rd, rs1, rs2 },
        FUNC_NEG => Instruction::Neg { rd, rs1 },
        FUNC_CMP => Instruction::Cmp { rs1, rs2 },
        FUNC_MULH => Instruction::Mulh { rd, rs1, rs2 },
        FUNC_ABS => Instruction::Abs { rd, rs1 },
        _ => Instruction::Illegal { word: w },
    }
}

fn decode_logic_r(w: Word) -> Instruction {
    let rd = decode_register(w, 19);
    let rs1 = decode_register(w, 16);
    let rs2 = decode_register(w, 13);
    let func = get_func(w);

    match func {
        FUNC_TMIN => Instruction::TMin { rd, rs1, rs2 },
        FUNC_TMAX => Instruction::TMax { rd, rs1, rs2 },
        FUNC_TCONS => Instruction::TCons { rd, rs1, rs2 },
        FUNC_TANY => Instruction::TAny { rd, rs1, rs2 },
        FUNC_TSUM => Instruction::TSum { rd, rs1, rs2 },
        FUNC_TMUL => Instruction::TMul { rd, rs1, rs2 },
        FUNC_TNOT => Instruction::TNot { rd, rs1 },
        FUNC_TSHIFT => Instruction::TShift { rd, rs1 },
        FUNC_TINV => Instruction::TInv { rd, rs1 },
        _ => Instruction::Illegal { word: w },
    }
}

fn decode_shift_r(w: Word) -> Instruction {
    let rd = decode_register(w, 19);
    let rs1 = decode_register(w, 16);
    let rs2 = decode_register(w, 13);
    let func = get_func(w);

    match func {
        FUNC_SHL => Instruction::Shl { rd, rs1, rs2 },
        FUNC_SHR => Instruction::Shr { rd, rs1, rs2 },
        FUNC_SHRL => Instruction::Shrl { rd, rs1, rs2 },
        FUNC_ROTL => Instruction::Rotl { rd, rs1, rs2 },
        FUNC_ROTR => Instruction::Rotr { rd, rs1, rs2 },
        _ => Instruction::Illegal { word: w },
    }
}

fn decode_load(w: Word, sub: i8) -> Instruction {
    // I-type: [5 opcode][3 rd][3 rs1][16 imm]
    let rd = decode_register(w, 19);
    let rs1 = decode_register(w, 16);
    let imm = decode_immediate(w, 0, 16);

    match sub {
        SUB_LOAD => Instruction::Load { rd, rs1, imm },
        SUB_LOADH => Instruction::LoadH { rd, rs1, imm },
        SUB_LOADB => Instruction::LoadB { rd, rs1, imm },
        _ => Instruction::Illegal { word: w },
    }
}

fn decode_store(w: Word, sub: i8) -> Instruction {
    // S-type: [5 opcode][3 imm_hi][3 rs1][3 rs2][13 imm_lo]
    let rs1 = decode_register(w, 16);
    let rs2 = decode_register(w, 13);
    let imm_lo = decode_immediate(w, 0, 13);
    let imm_hi = decode_immediate(w, 19, 3);
    // Reconstruct: imm = imm_hi * 3^13 + imm_lo
    // Actually, imm_hi is 3 trits placed at trit positions 13-15 of the full immediate,
    // and imm_lo is 13 trits at positions 0-12.
    let imm = imm_hi * (3i32.pow(13)) + imm_lo;

    match sub {
        SUB_STORE => Instruction::Store { rs1, rs2, imm },
        SUB_STOREH => Instruction::StoreH { rs1, rs2, imm },
        SUB_STOREB => Instruction::StoreB { rs1, rs2, imm },
        _ => Instruction::Illegal { word: w },
    }
}

fn decode_branch(w: Word, sub: i8) -> Instruction {
    // I-type: [5 opcode][3 rd(unused/rs1)][3 rs1(unused)][16 imm]
    // For branches, the "rd" field is repurposed. We use:
    // [5 opcode][3 rs1][3 unused][16 imm]
    let rs1 = decode_register(w, 19);
    let imm = decode_immediate(w, 0, 16);

    match sub {
        SUB_BEQ => Instruction::Beq { rs1, imm },
        SUB_BNE => Instruction::Bne { rs1, imm },
        SUB_BLT => Instruction::Blt { rs1, imm },
        SUB_BGT => Instruction::Bgt { rs1, imm },
        SUB_BLE => Instruction::Ble { rs1, imm },
        SUB_BGE => Instruction::Bge { rs1, imm },
        _ => Instruction::Illegal { word: w },
    }
}

fn decode_jump(w: Word, sub: i8) -> Instruction {
    match sub {
        SUB_JUMP => {
            // J-type: [5 opcode][3 rd(unused)][19 imm]
            let imm = decode_immediate(w, 0, 19);
            Instruction::Jump { imm }
        }
        SUB_JAL => {
            // J-type: [5 opcode][3 rd][19 imm]
            let rd = decode_register(w, 19);
            let imm = decode_immediate(w, 0, 19);
            Instruction::Jal { rd, imm }
        }
        SUB_JALR => {
            // I-type: [5 opcode][3 rd][3 rs1][16 imm]
            let rd = decode_register(w, 19);
            let rs1 = decode_register(w, 16);
            let imm = decode_immediate(w, 0, 16);
            Instruction::Jalr { rd, rs1, imm }
        }
        _ => Instruction::Illegal { word: w },
    }
}

fn decode_imm(w: Word, sub: i8) -> Instruction {
    // I-type: [5 opcode][3 rd][3 rs1][16 imm]
    let rd = decode_register(w, 19);
    let rs1 = decode_register(w, 16);
    let imm = decode_immediate(w, 0, 16);

    match sub {
        SUB_LOADI => Instruction::Loadi { rd, imm },
        SUB_LUI => Instruction::Lui { rd, imm },
        SUB_AUIPC => Instruction::Auipc { rd, imm },
        SUB_ADDI => Instruction::Addi { rd, rs1, imm },
        SUB_SUBI => Instruction::Subi { rd, rs1, imm },
        SUB_CMPI => Instruction::Cmpi { rs1: rd, imm },
        _ => Instruction::Illegal { word: w },
    }
}

fn decode_system(w: Word) -> Instruction {
    let rd = decode_register(w, 19);
    let rs1 = decode_register(w, 16);
    let rs2 = decode_register(w, 13);
    let func = get_func(w);

    match func {
        FUNC_NOP => Instruction::Nop,
        FUNC_HALT => Instruction::Halt,
        FUNC_IOREAD => Instruction::IoRead { rd, rs1 },
        FUNC_IOWRITE => Instruction::IoWrite { rs1, rs2 },
        FUNC_FADD => Instruction::Fadd { rd, rs1, rs2 },
        FUNC_FSUB => Instruction::Fsub { rd, rs1, rs2 },
        FUNC_FMUL => Instruction::Fmul { rd, rs1, rs2 },
        FUNC_FDIV => Instruction::Fdiv { rd, rs1, rs2 },
        FUNC_FSQRT => Instruction::Fsqrt { rd, rs1 },
        FUNC_FNEG => Instruction::Fneg { rd, rs1 },
        FUNC_FCMP => Instruction::Fcmp { rs1, rs2 },
        FUNC_FCVTIF => Instruction::Fcvtif { rd, rs1 },
        FUNC_FCVTFI => Instruction::Fcvtfi { rd, rs1 },
        FUNC_IRET => Instruction::Iret,
        FUNC_EI => Instruction::Ei,
        FUNC_DI => Instruction::Di,
        FUNC_TRAP => Instruction::Trap { rs1 },
        _ => Instruction::Illegal { word: w },
    }
}

// ============================================================
// Encode
// ============================================================

/// Encode an Instruction back into a 27-trit Word.
pub fn encode(instr: &Instruction) -> Word {
    match *instr {
        // Integer ALU (R-type)
        Instruction::Add { rd, rs1, rs2 } => encode_r(Trit::N, Trit::N, 0, rd, rs1, rs2, FUNC_ADD),
        Instruction::Sub { rd, rs1, rs2 } => encode_r(Trit::N, Trit::N, 0, rd, rs1, rs2, FUNC_SUB),
        Instruction::Mul { rd, rs1, rs2 } => encode_r(Trit::N, Trit::N, 0, rd, rs1, rs2, FUNC_MUL),
        Instruction::Div { rd, rs1, rs2 } => encode_r(Trit::N, Trit::N, 0, rd, rs1, rs2, FUNC_DIV),
        Instruction::Mod { rd, rs1, rs2 } => encode_r(Trit::N, Trit::N, 0, rd, rs1, rs2, FUNC_MOD),
        Instruction::Neg { rd, rs1 } => encode_r(Trit::N, Trit::N, 0, rd, rs1, 0, FUNC_NEG),
        Instruction::Cmp { rs1, rs2 } => encode_r(Trit::N, Trit::N, 0, 0, rs1, rs2, FUNC_CMP),
        Instruction::Mulh { rd, rs1, rs2 } => encode_r(Trit::N, Trit::N, 0, rd, rs1, rs2, FUNC_MULH),
        Instruction::Abs { rd, rs1 } => encode_r(Trit::N, Trit::N, 0, rd, rs1, 0, FUNC_ABS),

        // Ternary Logic (R-type)
        Instruction::TMin { rd, rs1, rs2 } => encode_r(Trit::N, Trit::Z, 0, rd, rs1, rs2, FUNC_TMIN),
        Instruction::TMax { rd, rs1, rs2 } => encode_r(Trit::N, Trit::Z, 0, rd, rs1, rs2, FUNC_TMAX),
        Instruction::TCons { rd, rs1, rs2 } => encode_r(Trit::N, Trit::Z, 0, rd, rs1, rs2, FUNC_TCONS),
        Instruction::TAny { rd, rs1, rs2 } => encode_r(Trit::N, Trit::Z, 0, rd, rs1, rs2, FUNC_TANY),
        Instruction::TSum { rd, rs1, rs2 } => encode_r(Trit::N, Trit::Z, 0, rd, rs1, rs2, FUNC_TSUM),
        Instruction::TMul { rd, rs1, rs2 } => encode_r(Trit::N, Trit::Z, 0, rd, rs1, rs2, FUNC_TMUL),
        Instruction::TNot { rd, rs1 } => encode_r(Trit::N, Trit::Z, 0, rd, rs1, 0, FUNC_TNOT),
        Instruction::TShift { rd, rs1 } => encode_r(Trit::N, Trit::Z, 0, rd, rs1, 0, FUNC_TSHIFT),
        Instruction::TInv { rd, rs1 } => encode_r(Trit::N, Trit::Z, 0, rd, rs1, 0, FUNC_TINV),

        // Shifts (R-type)
        Instruction::Shl { rd, rs1, rs2 } => encode_r(Trit::N, Trit::P, 0, rd, rs1, rs2, FUNC_SHL),
        Instruction::Shr { rd, rs1, rs2 } => encode_r(Trit::N, Trit::P, 0, rd, rs1, rs2, FUNC_SHR),
        Instruction::Shrl { rd, rs1, rs2 } => encode_r(Trit::N, Trit::P, 0, rd, rs1, rs2, FUNC_SHRL),
        Instruction::Rotl { rd, rs1, rs2 } => encode_r(Trit::N, Trit::P, 0, rd, rs1, rs2, FUNC_ROTL),
        Instruction::Rotr { rd, rs1, rs2 } => encode_r(Trit::N, Trit::P, 0, rd, rs1, rs2, FUNC_ROTR),

        // Loads (I-type)
        Instruction::Load { rd, rs1, imm } => encode_i(Trit::Z, Trit::N, SUB_LOAD, rd, rs1, imm),
        Instruction::LoadH { rd, rs1, imm } => encode_i(Trit::Z, Trit::N, SUB_LOADH, rd, rs1, imm),
        Instruction::LoadB { rd, rs1, imm } => encode_i(Trit::Z, Trit::N, SUB_LOADB, rd, rs1, imm),

        // Stores (S-type)
        Instruction::Store { rs1, rs2, imm } => encode_s(Trit::Z, Trit::Z, SUB_STORE, rs1, rs2, imm),
        Instruction::StoreH { rs1, rs2, imm } => encode_s(Trit::Z, Trit::Z, SUB_STOREH, rs1, rs2, imm),
        Instruction::StoreB { rs1, rs2, imm } => encode_s(Trit::Z, Trit::Z, SUB_STOREB, rs1, rs2, imm),

        // Branches (I-type) - rs1 in rd position
        Instruction::Beq { rs1, imm } => encode_i(Trit::Z, Trit::P, SUB_BEQ, rs1, 0, imm),
        Instruction::Bne { rs1, imm } => encode_i(Trit::Z, Trit::P, SUB_BNE, rs1, 0, imm),
        Instruction::Blt { rs1, imm } => encode_i(Trit::Z, Trit::P, SUB_BLT, rs1, 0, imm),
        Instruction::Bgt { rs1, imm } => encode_i(Trit::Z, Trit::P, SUB_BGT, rs1, 0, imm),
        Instruction::Ble { rs1, imm } => encode_i(Trit::Z, Trit::P, SUB_BLE, rs1, 0, imm),
        Instruction::Bge { rs1, imm } => encode_i(Trit::Z, Trit::P, SUB_BGE, rs1, 0, imm),

        // Jumps
        Instruction::Jump { imm } => encode_j(Trit::P, Trit::N, SUB_JUMP, 0, imm),
        Instruction::Jal { rd, imm } => encode_j(Trit::P, Trit::N, SUB_JAL, rd, imm),
        Instruction::Jalr { rd, rs1, imm } => encode_i(Trit::P, Trit::N, SUB_JALR, rd, rs1, imm),

        // Immediates (I-type)
        Instruction::Loadi { rd, imm } => encode_i(Trit::P, Trit::Z, SUB_LOADI, rd, 0, imm),
        Instruction::Lui { rd, imm } => encode_i(Trit::P, Trit::Z, SUB_LUI, rd, 0, imm),
        Instruction::Auipc { rd, imm } => encode_i(Trit::P, Trit::Z, SUB_AUIPC, rd, 0, imm),
        Instruction::Addi { rd, rs1, imm } => encode_i(Trit::P, Trit::Z, SUB_ADDI, rd, rs1, imm),
        Instruction::Subi { rd, rs1, imm } => encode_i(Trit::P, Trit::Z, SUB_SUBI, rd, rs1, imm),
        Instruction::Cmpi { rs1, imm } => encode_i(Trit::P, Trit::Z, SUB_CMPI, rs1, 0, imm),

        // Floating point (R-type, PP category)
        Instruction::Fadd { rd, rs1, rs2 } => encode_r(Trit::P, Trit::P, 0, rd, rs1, rs2, FUNC_FADD),
        Instruction::Fsub { rd, rs1, rs2 } => encode_r(Trit::P, Trit::P, 0, rd, rs1, rs2, FUNC_FSUB),
        Instruction::Fmul { rd, rs1, rs2 } => encode_r(Trit::P, Trit::P, 0, rd, rs1, rs2, FUNC_FMUL),
        Instruction::Fdiv { rd, rs1, rs2 } => encode_r(Trit::P, Trit::P, 0, rd, rs1, rs2, FUNC_FDIV),
        Instruction::Fsqrt { rd, rs1 } => encode_r(Trit::P, Trit::P, 0, rd, rs1, 0, FUNC_FSQRT),
        Instruction::Fneg { rd, rs1 } => encode_r(Trit::P, Trit::P, 0, rd, rs1, 0, FUNC_FNEG),
        Instruction::Fcmp { rs1, rs2 } => encode_r(Trit::P, Trit::P, 0, 0, rs1, rs2, FUNC_FCMP),
        Instruction::Fcvtif { rd, rs1 } => encode_r(Trit::P, Trit::P, 0, rd, rs1, 0, FUNC_FCVTIF),
        Instruction::Fcvtfi { rd, rs1 } => encode_r(Trit::P, Trit::P, 0, rd, rs1, 0, FUNC_FCVTFI),

        // System (R-type)
        Instruction::Nop => encode_r(Trit::P, Trit::P, 0, 0, 0, 0, FUNC_NOP),
        Instruction::Halt => encode_r(Trit::P, Trit::P, 0, 0, 0, 0, FUNC_HALT),
        Instruction::IoRead { rd, rs1 } => encode_r(Trit::P, Trit::P, 0, rd, rs1, 0, FUNC_IOREAD),
        Instruction::IoWrite { rs1, rs2 } => encode_r(Trit::P, Trit::P, 0, 0, rs1, rs2, FUNC_IOWRITE),
        Instruction::Iret => encode_r(Trit::P, Trit::P, 0, 0, 0, 0, FUNC_IRET),
        Instruction::Ei => encode_r(Trit::P, Trit::P, 0, 0, 0, 0, FUNC_EI),
        Instruction::Di => encode_r(Trit::P, Trit::P, 0, 0, 0, 0, FUNC_DI),
        Instruction::Trap { rs1 } => encode_r(Trit::P, Trit::P, 0, 0, rs1, 0, FUNC_TRAP),

        Instruction::Illegal { word } => word,
    }
}

/// Encode an R-type instruction.
/// Layout: [5 opcode][3 rd][3 rs1][3 rs2][5 func][8 reserved]
fn encode_r(cat_hi: Trit, cat_lo: Trit, sub: i8, rd: u8, rs1: u8, rs2: u8, func: i8) -> Word {
    let mut w = encode_opcode(cat_hi, cat_lo, sub);
    w = place_trits(w, encode_register(rd), 19, 3);
    w = place_trits(w, encode_register(rs1), 16, 3);
    w = place_trits(w, encode_register(rs2), 13, 3);
    w = place_trits(w, encode_immediate(func as i32, 5), 8, 5);
    w
}

/// Encode an I-type instruction.
/// Layout: [5 opcode][3 rd][3 rs1][16 imm]
fn encode_i(cat_hi: Trit, cat_lo: Trit, sub: i8, rd: u8, rs1: u8, imm: i32) -> Word {
    let mut w = encode_opcode(cat_hi, cat_lo, sub);
    w = place_trits(w, encode_register(rd), 19, 3);
    w = place_trits(w, encode_register(rs1), 16, 3);
    w = place_trits(w, encode_immediate(imm, 16), 0, 16);
    w
}

/// Encode an S-type instruction.
/// Layout: [5 opcode][3 imm_hi][3 rs1][3 rs2][13 imm_lo]
fn encode_s(cat_hi: Trit, cat_lo: Trit, sub: i8, rs1: u8, rs2: u8, imm: i32) -> Word {
    // Split immediate: lower 13 trits and upper 3 trits
    let imm_word = Word::from_i64(imm as i64);
    let imm_lo = imm_word.extract_trits(0, 13);
    let imm_hi = imm_word.extract_trits(13, 3);

    let mut w = encode_opcode(cat_hi, cat_lo, sub);
    w = place_trits(w, imm_hi, 19, 3);
    w = place_trits(w, encode_register(rs1), 16, 3);
    w = place_trits(w, encode_register(rs2), 13, 3);
    w = place_trits(w, imm_lo, 0, 13);
    w
}

/// Encode a J-type instruction.
/// Layout: [5 opcode][3 rd][19 imm]
fn encode_j(cat_hi: Trit, cat_lo: Trit, sub: i8, rd: u8, imm: i32) -> Word {
    let mut w = encode_opcode(cat_hi, cat_lo, sub);
    w = place_trits(w, encode_register(rd), 19, 3);
    w = place_trits(w, encode_immediate(imm, 19), 0, 19);
    w
}

#[cfg(test)]
mod tests {
    use super::*;

    fn roundtrip(instr: Instruction) {
        let word = encode(&instr);
        let decoded = decode(word);
        assert_eq!(decoded, instr, "roundtrip failed for {:?}", instr);
    }

    #[test]
    fn test_add_roundtrip() {
        roundtrip(Instruction::Add { rd: 4, rs1: 5, rs2: 6 });
    }

    #[test]
    fn test_sub_roundtrip() {
        roundtrip(Instruction::Sub { rd: 1, rs1: 2, rs2: 3 });
    }

    #[test]
    fn test_mul_roundtrip() {
        roundtrip(Instruction::Mul { rd: 10, rs1: 11, rs2: 12 });
    }

    #[test]
    fn test_neg_roundtrip() {
        roundtrip(Instruction::Neg { rd: 4, rs1: 5 });
    }

    #[test]
    fn test_cmp_roundtrip() {
        roundtrip(Instruction::Cmp { rs1: 3, rs2: 7 });
    }

    #[test]
    fn test_loadi_roundtrip() {
        roundtrip(Instruction::Loadi { rd: 4, imm: 42 });
        roundtrip(Instruction::Loadi { rd: 4, imm: -42 });
        roundtrip(Instruction::Loadi { rd: 4, imm: 0 });
    }

    #[test]
    fn test_lui_roundtrip() {
        roundtrip(Instruction::Lui { rd: 5, imm: 100 });
    }

    #[test]
    fn test_addi_roundtrip() {
        roundtrip(Instruction::Addi { rd: 4, rs1: 5, imm: 10 });
        roundtrip(Instruction::Addi { rd: 4, rs1: 5, imm: -10 });
    }

    #[test]
    fn test_load_roundtrip() {
        roundtrip(Instruction::Load { rd: 4, rs1: 5, imm: 10 });
    }

    #[test]
    fn test_store_roundtrip() {
        roundtrip(Instruction::Store { rs1: 5, rs2: 6, imm: 10 });
        roundtrip(Instruction::Store { rs1: 5, rs2: 6, imm: -10 });
        roundtrip(Instruction::Store { rs1: 5, rs2: 6, imm: 0 });
    }

    #[test]
    fn test_branch_roundtrip() {
        roundtrip(Instruction::Beq { rs1: 4, imm: 5 });
        roundtrip(Instruction::Bne { rs1: 4, imm: -3 });
        roundtrip(Instruction::Blt { rs1: 4, imm: 10 });
        roundtrip(Instruction::Bgt { rs1: 4, imm: 10 });
        roundtrip(Instruction::Ble { rs1: 4, imm: 10 });
        roundtrip(Instruction::Bge { rs1: 4, imm: 10 });
    }

    #[test]
    fn test_jump_roundtrip() {
        roundtrip(Instruction::Jump { imm: 100 });
        roundtrip(Instruction::Jal { rd: 1, imm: 50 });
        roundtrip(Instruction::Jalr { rd: 1, rs1: 5, imm: 10 });
    }

    #[test]
    fn test_nop_halt_roundtrip() {
        roundtrip(Instruction::Nop);
        roundtrip(Instruction::Halt);
    }

    #[test]
    fn test_ternary_logic_roundtrip() {
        roundtrip(Instruction::TMin { rd: 4, rs1: 5, rs2: 6 });
        roundtrip(Instruction::TMax { rd: 4, rs1: 5, rs2: 6 });
        roundtrip(Instruction::TNot { rd: 4, rs1: 5 });
    }

    #[test]
    fn test_shift_roundtrip() {
        roundtrip(Instruction::Shl { rd: 4, rs1: 5, rs2: 6 });
        roundtrip(Instruction::Shr { rd: 4, rs1: 5, rs2: 6 });
    }

    #[test]
    fn test_io_roundtrip() {
        roundtrip(Instruction::IoRead { rd: 4, rs1: 5 });
        roundtrip(Instruction::IoWrite { rs1: 5, rs2: 6 });
    }

    #[test]
    fn test_fadd_roundtrip() {
        roundtrip(Instruction::Fadd { rd: 4, rs1: 5, rs2: 6 });
    }

    #[test]
    fn test_fsub_roundtrip() {
        roundtrip(Instruction::Fsub { rd: 4, rs1: 5, rs2: 6 });
    }

    #[test]
    fn test_fmul_roundtrip() {
        roundtrip(Instruction::Fmul { rd: 4, rs1: 5, rs2: 6 });
    }

    #[test]
    fn test_fdiv_roundtrip() {
        roundtrip(Instruction::Fdiv { rd: 4, rs1: 5, rs2: 6 });
    }

    #[test]
    fn test_fsqrt_roundtrip() {
        roundtrip(Instruction::Fsqrt { rd: 4, rs1: 5 });
    }

    #[test]
    fn test_fneg_roundtrip() {
        roundtrip(Instruction::Fneg { rd: 4, rs1: 5 });
    }

    #[test]
    fn test_fcmp_roundtrip() {
        roundtrip(Instruction::Fcmp { rs1: 5, rs2: 6 });
    }

    #[test]
    fn test_fcvtif_roundtrip() {
        roundtrip(Instruction::Fcvtif { rd: 4, rs1: 5 });
    }

    #[test]
    fn test_fcvtfi_roundtrip() {
        roundtrip(Instruction::Fcvtfi { rd: 4, rs1: 5 });
    }

    #[test]
    fn test_all_registers() {
        // Test register encoding for all 27 registers
        for r in 0..27u8 {
            let instr = Instruction::Loadi { rd: r, imm: 0 };
            roundtrip(instr);
        }
    }

    #[test]
    fn test_cmpi_roundtrip() {
        roundtrip(Instruction::Cmpi { rs1: 4, imm: 42 });
    }

    #[test]
    fn test_auipc_roundtrip() {
        roundtrip(Instruction::Auipc { rd: 5, imm: 100 });
    }

    #[test]
    fn test_mulh_roundtrip() {
        roundtrip(Instruction::Mulh { rd: 4, rs1: 5, rs2: 6 });
    }

    #[test]
    fn test_abs_roundtrip() {
        roundtrip(Instruction::Abs { rd: 4, rs1: 5 });
    }

    #[test]
    fn test_subi_roundtrip() {
        roundtrip(Instruction::Subi { rd: 4, rs1: 5, imm: 10 });
        roundtrip(Instruction::Subi { rd: 4, rs1: 5, imm: -10 });
    }

    #[test]
    fn test_iret_roundtrip() {
        roundtrip(Instruction::Iret);
    }

    #[test]
    fn test_ei_roundtrip() {
        roundtrip(Instruction::Ei);
    }

    #[test]
    fn test_di_roundtrip() {
        roundtrip(Instruction::Di);
    }

    #[test]
    fn test_trap_roundtrip() {
        roundtrip(Instruction::Trap { rs1: 4 });
    }
}
