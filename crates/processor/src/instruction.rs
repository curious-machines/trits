use trit_core::Word;

/// Number of general-purpose registers.
pub const NUM_REGISTERS: usize = 27;

/// Register aliases.
pub const REG_ZERO: u8 = 0;
pub const REG_RA: u8 = 1;   // return address
pub const REG_SP: u8 = 2;   // stack pointer
pub const REG_FP: u8 = 3;   // frame pointer
pub const REG_GP: u8 = 26;  // global pointer

/// The full instruction set for the balanced ternary processor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Instruction {
    // Integer ALU (R-type)
    Add { rd: u8, rs1: u8, rs2: u8 },
    Sub { rd: u8, rs1: u8, rs2: u8 },
    Mul { rd: u8, rs1: u8, rs2: u8 },
    Div { rd: u8, rs1: u8, rs2: u8 },
    Mod { rd: u8, rs1: u8, rs2: u8 },
    Neg { rd: u8, rs1: u8 },
    Cmp { rs1: u8, rs2: u8 },
    Mulh { rd: u8, rs1: u8, rs2: u8 },
    Abs { rd: u8, rs1: u8 },

    // Ternary Logic (R-type)
    TMin { rd: u8, rs1: u8, rs2: u8 },
    TMax { rd: u8, rs1: u8, rs2: u8 },
    TCons { rd: u8, rs1: u8, rs2: u8 },
    TAny { rd: u8, rs1: u8, rs2: u8 },
    TSum { rd: u8, rs1: u8, rs2: u8 },
    TMul { rd: u8, rs1: u8, rs2: u8 },
    TNot { rd: u8, rs1: u8 },
    TShift { rd: u8, rs1: u8 },
    TInv { rd: u8, rs1: u8 },

    // Shifts (R-type)
    Shl { rd: u8, rs1: u8, rs2: u8 },
    Shr { rd: u8, rs1: u8, rs2: u8 },
    Shrl { rd: u8, rs1: u8, rs2: u8 },
    Rotl { rd: u8, rs1: u8, rs2: u8 },
    Rotr { rd: u8, rs1: u8, rs2: u8 },

    // Loads (I-type)
    Load { rd: u8, rs1: u8, imm: i32 },
    LoadH { rd: u8, rs1: u8, imm: i32 },
    LoadB { rd: u8, rs1: u8, imm: i32 },

    // Stores (S-type)
    Store { rs1: u8, rs2: u8, imm: i32 },
    StoreH { rs1: u8, rs2: u8, imm: i32 },
    StoreB { rs1: u8, rs2: u8, imm: i32 },

    // Branches (I-type)
    Beq { rs1: u8, imm: i32 },
    Bne { rs1: u8, imm: i32 },
    Blt { rs1: u8, imm: i32 },
    Bgt { rs1: u8, imm: i32 },
    Ble { rs1: u8, imm: i32 },
    Bge { rs1: u8, imm: i32 },

    // Jumps
    Jump { imm: i32 },
    Jal { rd: u8, imm: i32 },
    Jalr { rd: u8, rs1: u8, imm: i32 },

    // Immediates (I-type)
    Loadi { rd: u8, imm: i32 },
    Lui { rd: u8, imm: i32 },
    Auipc { rd: u8, imm: i32 },
    Addi { rd: u8, rs1: u8, imm: i32 },
    Subi { rd: u8, rs1: u8, imm: i32 },
    Cmpi { rs1: u8, imm: i32 },

    // Floating point (R-type, PP category)
    Fadd { rd: u8, rs1: u8, rs2: u8 },
    Fsub { rd: u8, rs1: u8, rs2: u8 },
    Fmul { rd: u8, rs1: u8, rs2: u8 },
    Fdiv { rd: u8, rs1: u8, rs2: u8 },
    Fsqrt { rd: u8, rs1: u8 },
    Fneg { rd: u8, rs1: u8 },
    Fcmp { rs1: u8, rs2: u8 },
    Fcvtif { rd: u8, rs1: u8 },   // Convert int to float
    Fcvtfi { rd: u8, rs1: u8 },   // Convert float to int

    // System
    Nop,
    Halt,
    IoRead { rd: u8, rs1: u8 },
    IoWrite { rs1: u8, rs2: u8 },
    Iret,
    Ei,
    Di,
    Trap { rs1: u8 },

    // Unknown/illegal
    Illegal { word: Word },
}
