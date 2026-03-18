use std::fmt;
use trit_core::{Trit, Word, TritFloat, arithmetic, logic, float};
use crate::cpu::Cpu;
use crate::instruction::Instruction;
use crate::io::{MMIO_KB_STATUS, MMIO_KB_DATA, MMIO_KB_INTERRUPT};
use crate::memory::MemoryError;

/// Result of executing a single instruction.
#[derive(Debug, PartialEq, Eq)]
pub enum ExecuteResult {
    Continue,
    Halt,
}

/// Error during execution.
#[derive(Debug)]
pub enum ExecuteError {
    MemoryError(MemoryError),
    DivideByZero,
    IllegalInstruction,
}

impl fmt::Display for ExecuteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ExecuteError::MemoryError(e) => write!(f, "memory error: {e}"),
            ExecuteError::DivideByZero => write!(f, "divide by zero"),
            ExecuteError::IllegalInstruction => write!(f, "illegal instruction"),
        }
    }
}

impl From<MemoryError> for ExecuteError {
    fn from(e: MemoryError) -> Self {
        ExecuteError::MemoryError(e)
    }
}

/// Execute a single instruction on the given CPU.
///
/// This function handles PC updates:
/// - For branches: sets PC = PC + imm (taken) or PC + 1 (not taken)
/// - For jumps: sets PC directly
/// - For all other instructions: PC += 1
pub fn execute(cpu: &mut Cpu, instr: Instruction) -> Result<ExecuteResult, ExecuteError> {
    let current_pc = cpu.pc;

    match instr {
        // ============================================================
        // Integer ALU
        // ============================================================
        Instruction::Add { rd, rs1, rs2 } => {
            let (result, overflow) = arithmetic::add(cpu.read_reg(rs1), cpu.read_reg(rs2));
            cpu.write_reg(rd, result);
            if overflow {
                cpu.overflow = Trit::P;
            }
            cpu.advance_pc();
        }
        Instruction::Sub { rd, rs1, rs2 } => {
            let (result, overflow) = arithmetic::sub(cpu.read_reg(rs1), cpu.read_reg(rs2));
            cpu.write_reg(rd, result);
            if overflow {
                cpu.overflow = Trit::P;
            }
            cpu.advance_pc();
        }
        Instruction::Mul { rd, rs1, rs2 } => {
            let (result, overflow) = arithmetic::mul(cpu.read_reg(rs1), cpu.read_reg(rs2));
            cpu.write_reg(rd, result);
            if overflow {
                cpu.overflow = Trit::P;
            }
            cpu.advance_pc();
        }
        Instruction::Div { rd, rs1, rs2 } => {
            match arithmetic::div(cpu.read_reg(rs1), cpu.read_reg(rs2)) {
                Some((quot, _rem)) => {
                    cpu.write_reg(rd, quot);
                }
                None => {
                    return Err(ExecuteError::DivideByZero);
                }
            }
            cpu.advance_pc();
        }
        Instruction::Mod { rd, rs1, rs2 } => {
            match arithmetic::div(cpu.read_reg(rs1), cpu.read_reg(rs2)) {
                Some((_quot, rem)) => {
                    cpu.write_reg(rd, rem);
                }
                None => {
                    return Err(ExecuteError::DivideByZero);
                }
            }
            cpu.advance_pc();
        }
        Instruction::Neg { rd, rs1 } => {
            let result = arithmetic::neg(cpu.read_reg(rs1));
            cpu.write_reg(rd, result);
            cpu.advance_pc();
        }
        Instruction::Cmp { rs1, rs2 } => {
            cpu.condition = arithmetic::compare(cpu.read_reg(rs1), cpu.read_reg(rs2));
            cpu.advance_pc();
        }
        Instruction::Mulh { rd, rs1, rs2 } => {
            let a = cpu.read_reg(rs1).to_i64() as i128;
            let b = cpu.read_reg(rs2).to_i64() as i128;
            let product = a * b;
            let base = 3i128.pow(27);
            let half = (base - 1) / 2;
            let mut low = product % base;
            if low > half { low -= base; }
            if low < -half { low += base; }
            let high = (product - low) / base;
            cpu.write_reg(rd, Word::from_i64(high as i64));
            cpu.advance_pc();
        }
        Instruction::Abs { rd, rs1 } => {
            let val = cpu.read_reg(rs1).to_i64();
            let result = if val < 0 {
                arithmetic::neg(cpu.read_reg(rs1))
            } else {
                cpu.read_reg(rs1)
            };
            cpu.write_reg(rd, result);
            cpu.advance_pc();
        }

        // ============================================================
        // Ternary Logic
        // ============================================================
        Instruction::TMin { rd, rs1, rs2 } => {
            cpu.write_reg(rd, logic::tmin(cpu.read_reg(rs1), cpu.read_reg(rs2)));
            cpu.advance_pc();
        }
        Instruction::TMax { rd, rs1, rs2 } => {
            cpu.write_reg(rd, logic::tmax(cpu.read_reg(rs1), cpu.read_reg(rs2)));
            cpu.advance_pc();
        }
        Instruction::TCons { rd, rs1, rs2 } => {
            cpu.write_reg(rd, logic::tcons(cpu.read_reg(rs1), cpu.read_reg(rs2)));
            cpu.advance_pc();
        }
        Instruction::TAny { rd, rs1, rs2 } => {
            cpu.write_reg(rd, logic::tany(cpu.read_reg(rs1), cpu.read_reg(rs2)));
            cpu.advance_pc();
        }
        Instruction::TSum { rd, rs1, rs2 } => {
            cpu.write_reg(rd, logic::tsum_word(cpu.read_reg(rs1), cpu.read_reg(rs2)));
            cpu.advance_pc();
        }
        Instruction::TMul { rd, rs1, rs2 } => {
            cpu.write_reg(rd, logic::tmul_word(cpu.read_reg(rs1), cpu.read_reg(rs2)));
            cpu.advance_pc();
        }
        Instruction::TNot { rd, rs1 } => {
            cpu.write_reg(rd, logic::tnot(cpu.read_reg(rs1)));
            cpu.advance_pc();
        }
        Instruction::TShift { rd, rs1 } => {
            cpu.write_reg(rd, logic::tshift(cpu.read_reg(rs1)));
            cpu.advance_pc();
        }
        Instruction::TInv { rd, rs1 } => {
            cpu.write_reg(rd, logic::tinv(cpu.read_reg(rs1)));
            cpu.advance_pc();
        }

        // ============================================================
        // Shifts
        // ============================================================
        Instruction::Shl { rd, rs1, rs2 } => {
            let amount = cpu.read_reg(rs2).to_i64();
            cpu.write_reg(rd, logic::shift_left(cpu.read_reg(rs1), amount.max(0) as u32));
            cpu.advance_pc();
        }
        Instruction::Shr { rd, rs1, rs2 } => {
            let amount = cpu.read_reg(rs2).to_i64();
            cpu.write_reg(rd, logic::shift_right(cpu.read_reg(rs1), amount.max(0) as u32));
            cpu.advance_pc();
        }
        Instruction::Shrl { rd, rs1, rs2 } => {
            let amount = cpu.read_reg(rs2).to_i64();
            cpu.write_reg(rd, logic::shift_right_logical(cpu.read_reg(rs1), amount.max(0) as u32));
            cpu.advance_pc();
        }
        Instruction::Rotl { rd, rs1, rs2 } => {
            let amount = cpu.read_reg(rs2).to_i64();
            cpu.write_reg(rd, logic::rotate_left(cpu.read_reg(rs1), amount.max(0) as u32));
            cpu.advance_pc();
        }
        Instruction::Rotr { rd, rs1, rs2 } => {
            let amount = cpu.read_reg(rs2).to_i64();
            cpu.write_reg(rd, logic::rotate_right(cpu.read_reg(rs1), amount.max(0) as u32));
            cpu.advance_pc();
        }

        // ============================================================
        // Loads
        // ============================================================
        Instruction::Load { rd, rs1, imm } => {
            let addr = compute_addr(cpu.read_reg(rs1), imm);
            let addr_val = addr.to_i64();
            let val = match addr_val {
                MMIO_KB_STATUS => cpu.io.keyboard_status(),
                MMIO_KB_DATA => cpu.io.keyboard_read(),
                MMIO_KB_INTERRUPT => {
                    if cpu.io.keyboard_interrupt_enabled {
                        Word::from_i64(1)
                    } else {
                        Word::ZERO
                    }
                }
                _ => cpu.memory.read(addr)?,
            };
            cpu.write_reg(rd, val);
            cpu.advance_pc();
        }
        Instruction::LoadH { rd, rs1, imm } => {
            // Load half-word (14 trits) from memory, sign-extend to 27 trits
            let addr = compute_addr(cpu.read_reg(rs1), imm);
            let val = cpu.memory.read(addr)?;
            let half = val.extract_trits(0, 14).sign_extend(14);
            cpu.write_reg(rd, half);
            cpu.advance_pc();
        }
        Instruction::LoadB { rd, rs1, imm } => {
            // Load byte/tryte (3 trits) from memory, sign-extend to 27 trits
            let addr = compute_addr(cpu.read_reg(rs1), imm);
            let val = cpu.memory.read(addr)?;
            let byte = val.extract_trits(0, 3).sign_extend(3);
            cpu.write_reg(rd, byte);
            cpu.advance_pc();
        }

        // ============================================================
        // Stores
        // ============================================================
        Instruction::Store { rs1, rs2, imm } => {
            let addr = compute_addr(cpu.read_reg(rs1), imm);
            let addr_val = addr.to_i64();
            let val = cpu.read_reg(rs2);
            match addr_val {
                MMIO_KB_INTERRUPT => {
                    cpu.io.keyboard_interrupt_enabled = val.to_i64() > 0;
                }
                _ => {
                    cpu.memory.write(addr, val)?;
                }
            }
            cpu.advance_pc();
        }
        Instruction::StoreH { rs1, rs2, imm } => {
            // Store lower 14 trits of rs2 into the lower 14 trits of the memory word
            let addr = compute_addr(cpu.read_reg(rs1), imm);
            let val = cpu.read_reg(rs2);
            let mut mem_val = cpu.memory.read(addr)?;
            for i in 0..14 {
                mem_val = mem_val.set_trit(i, val.get_trit(i));
            }
            cpu.memory.write(addr, mem_val)?;
            cpu.advance_pc();
        }
        Instruction::StoreB { rs1, rs2, imm } => {
            // Store lower 3 trits of rs2 into the lower 3 trits of the memory word
            let addr = compute_addr(cpu.read_reg(rs1), imm);
            let val = cpu.read_reg(rs2);
            let mut mem_val = cpu.memory.read(addr)?;
            for i in 0..3 {
                mem_val = mem_val.set_trit(i, val.get_trit(i));
            }
            cpu.memory.write(addr, mem_val)?;
            cpu.advance_pc();
        }

        // ============================================================
        // Branches
        // ============================================================
        Instruction::Beq { rs1: _, imm } => {
            if cpu.condition == Trit::Z {
                cpu.pc = add_offset(current_pc, imm);
            } else {
                cpu.advance_pc();
            }
        }
        Instruction::Bne { rs1: _, imm } => {
            if cpu.condition != Trit::Z {
                cpu.pc = add_offset(current_pc, imm);
            } else {
                cpu.advance_pc();
            }
        }
        Instruction::Blt { rs1: _, imm } => {
            if cpu.condition == Trit::N {
                cpu.pc = add_offset(current_pc, imm);
            } else {
                cpu.advance_pc();
            }
        }
        Instruction::Bgt { rs1: _, imm } => {
            if cpu.condition == Trit::P {
                cpu.pc = add_offset(current_pc, imm);
            } else {
                cpu.advance_pc();
            }
        }
        Instruction::Ble { rs1: _, imm } => {
            if cpu.condition != Trit::P {
                cpu.pc = add_offset(current_pc, imm);
            } else {
                cpu.advance_pc();
            }
        }
        Instruction::Bge { rs1: _, imm } => {
            if cpu.condition != Trit::N {
                cpu.pc = add_offset(current_pc, imm);
            } else {
                cpu.advance_pc();
            }
        }

        // ============================================================
        // Jumps
        // ============================================================
        Instruction::Jump { imm } => {
            cpu.pc = add_offset(current_pc, imm);
        }
        Instruction::Jal { rd, imm } => {
            let return_addr = add_offset(current_pc, 1);
            cpu.write_reg(rd, return_addr);
            cpu.pc = add_offset(current_pc, imm);
        }
        Instruction::Jalr { rd, rs1, imm } => {
            let return_addr = add_offset(current_pc, 1);
            let target = add_offset(cpu.read_reg(rs1), imm);
            cpu.write_reg(rd, return_addr);
            cpu.pc = target;
        }

        // ============================================================
        // Immediates
        // ============================================================
        Instruction::Loadi { rd, imm } => {
            cpu.write_reg(rd, Word::from_i64(imm as i64));
            cpu.advance_pc();
        }
        Instruction::Lui { rd, imm } => {
            // Place the 16-trit immediate in the upper portion, shifted left by 11 trits
            let shifted = logic::shift_left(Word::from_i64(imm as i64), 11);
            cpu.write_reg(rd, shifted);
            cpu.advance_pc();
        }
        Instruction::Auipc { rd, imm } => {
            let shifted = logic::shift_left(Word::from_i64(imm as i64), 11);
            let (result, _) = arithmetic::add(current_pc, shifted);
            cpu.write_reg(rd, result);
            cpu.advance_pc();
        }
        Instruction::Addi { rd, rs1, imm } => {
            let imm_word = Word::from_i64(imm as i64);
            let (result, overflow) = arithmetic::add(cpu.read_reg(rs1), imm_word);
            cpu.write_reg(rd, result);
            if overflow {
                cpu.overflow = Trit::P;
            }
            cpu.advance_pc();
        }
        Instruction::Subi { rd, rs1, imm } => {
            let imm_word = Word::from_i64(imm as i64);
            let (result, overflow) = arithmetic::sub(cpu.read_reg(rs1), imm_word);
            cpu.write_reg(rd, result);
            if overflow {
                cpu.overflow = Trit::P;
            }
            cpu.advance_pc();
        }
        Instruction::Cmpi { rs1, imm } => {
            let imm_word = Word::from_i64(imm as i64);
            cpu.condition = arithmetic::compare(cpu.read_reg(rs1), imm_word);
            cpu.advance_pc();
        }

        // ============================================================
        // System
        // ============================================================
        Instruction::Nop => {
            cpu.advance_pc();
        }
        Instruction::Halt => {
            cpu.halted = true;
            return Ok(ExecuteResult::Halt);
        }
        Instruction::IoRead { rd, rs1 } => {
            let port = cpu.read_reg(rs1);
            let val = cpu.io.read(port);
            cpu.write_reg(rd, val);
            cpu.advance_pc();
        }
        Instruction::IoWrite { rs1, rs2 } => {
            let port = cpu.read_reg(rs1);
            let val = cpu.read_reg(rs2);
            cpu.io.write(port, val);
            cpu.advance_pc();
        }
        Instruction::Iret => {
            if let Some(saved_pc) = cpu.interrupt_saved_pc.take() {
                cpu.pc = saved_pc;
                cpu.interrupt_enabled = true;
            } else {
                // No saved PC; treat as NOP
                cpu.advance_pc();
            }
        }
        Instruction::Ei => {
            cpu.interrupt_enabled = true;
            cpu.advance_pc();
        }
        Instruction::Di => {
            cpu.interrupt_enabled = false;
            cpu.advance_pc();
        }
        Instruction::Trap { rs1 } => {
            let trap_num = cpu.read_reg(rs1).to_i64() as u8;
            cpu.interrupt_saved_pc = Some(add_offset(current_pc, 1));
            cpu.interrupt_enabled = false;
            let (addr, _) = arithmetic::add(cpu.interrupt_vector_base, Word::from_i64(trap_num as i64));
            cpu.pc = addr;
        }

        // ============================================================
        // Floating Point
        // ============================================================
        Instruction::Fadd { rd, rs1, rs2 } => {
            let a = TritFloat::from_word(cpu.read_reg(rs1));
            let b = TritFloat::from_word(cpu.read_reg(rs2));
            let result = float::fadd(a, b);
            if result.is_nan() || result.is_infinite() {
                cpu.fp_exception = Trit::P;
            }
            cpu.write_reg(rd, result.to_word());
            cpu.advance_pc();
        }
        Instruction::Fsub { rd, rs1, rs2 } => {
            let a = TritFloat::from_word(cpu.read_reg(rs1));
            let b = TritFloat::from_word(cpu.read_reg(rs2));
            let result = float::fsub(a, b);
            if result.is_nan() || result.is_infinite() {
                cpu.fp_exception = Trit::P;
            }
            cpu.write_reg(rd, result.to_word());
            cpu.advance_pc();
        }
        Instruction::Fmul { rd, rs1, rs2 } => {
            let a = TritFloat::from_word(cpu.read_reg(rs1));
            let b = TritFloat::from_word(cpu.read_reg(rs2));
            let result = float::fmul(a, b);
            if result.is_nan() || result.is_infinite() {
                cpu.fp_exception = Trit::P;
            }
            cpu.write_reg(rd, result.to_word());
            cpu.advance_pc();
        }
        Instruction::Fdiv { rd, rs1, rs2 } => {
            let a = TritFloat::from_word(cpu.read_reg(rs1));
            let b = TritFloat::from_word(cpu.read_reg(rs2));
            let result = float::fdiv(a, b);
            if result.is_nan() || result.is_infinite() {
                cpu.fp_exception = Trit::P;
            }
            cpu.write_reg(rd, result.to_word());
            cpu.advance_pc();
        }
        Instruction::Fsqrt { rd, rs1 } => {
            let a = TritFloat::from_word(cpu.read_reg(rs1));
            let result = float::fsqrt(a);
            if result.is_nan() || result.is_infinite() {
                cpu.fp_exception = Trit::P;
            }
            cpu.write_reg(rd, result.to_word());
            cpu.advance_pc();
        }
        Instruction::Fneg { rd, rs1 } => {
            let a = TritFloat::from_word(cpu.read_reg(rs1));
            let result = float::fneg(a);
            cpu.write_reg(rd, result.to_word());
            cpu.advance_pc();
        }
        Instruction::Fcmp { rs1, rs2 } => {
            let a = TritFloat::from_word(cpu.read_reg(rs1));
            let b = TritFloat::from_word(cpu.read_reg(rs2));
            cpu.condition = float::fcmp(a, b);
            cpu.advance_pc();
        }
        Instruction::Fcvtif { rd, rs1 } => {
            let int_val = cpu.read_reg(rs1).to_i64();
            let result = TritFloat::from_i64(int_val);
            cpu.write_reg(rd, result.to_word());
            cpu.advance_pc();
        }
        Instruction::Fcvtfi { rd, rs1 } => {
            let f = TritFloat::from_word(cpu.read_reg(rs1));
            let int_val = f.to_i64();
            cpu.write_reg(rd, Word::from_i64(int_val));
            cpu.advance_pc();
        }

        Instruction::Illegal { .. } => {
            return Err(ExecuteError::IllegalInstruction);
        }
    }

    Ok(ExecuteResult::Continue)
}

/// Compute memory address: base + sign-extended immediate.
fn compute_addr(base: Word, imm: i32) -> Word {
    let (result, _) = arithmetic::add(base, Word::from_i64(imm as i64));
    result
}

/// Add a signed offset to a word (used for PC-relative calculations).
fn add_offset(base: Word, offset: i32) -> Word {
    let (result, _) = arithmetic::add(base, Word::from_i64(offset as i64));
    result
}
