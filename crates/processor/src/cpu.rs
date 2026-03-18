use trit_core::{Trit, Word, arithmetic};
use crate::decode;
use crate::execute::{self, ExecuteResult, ExecuteError};
use crate::instruction::NUM_REGISTERS;
use crate::memory::Memory;
use crate::io::IoController;

/// Default memory size: 2^16 = 65536 words.
pub const DEFAULT_MEMORY_SIZE: usize = 65536;

/// Default base address for the interrupt vector table.
pub const DEFAULT_INTERRUPT_VECTOR_BASE: i64 = 65400;

/// The balanced ternary processor.
pub struct Cpu {
    pub registers: [Word; 27],
    pub pc: Word,
    pub condition: Trit,
    pub overflow: Trit,
    pub fp_exception: Trit,
    pub memory: Memory,
    pub io: IoController,
    pub halted: bool,
    pub cycle_count: u64,
    pub interrupt_enabled: bool,
    pub interrupt_pending: Vec<u8>,
    pub interrupt_saved_pc: Option<Word>,
    pub interrupt_vector_base: Word,
}

impl Cpu {
    /// Create a new CPU with the given memory size. All state is zeroed.
    pub fn new(memory_size: usize) -> Cpu {
        Cpu {
            registers: [Word::ZERO; 27],
            pc: Word::ZERO,
            condition: Trit::Z,
            overflow: Trit::Z,
            fp_exception: Trit::Z,
            memory: Memory::new(memory_size),
            io: IoController::new(),
            halted: false,
            cycle_count: 0,
            interrupt_enabled: false,
            interrupt_pending: Vec::new(),
            interrupt_saved_pc: None,
            interrupt_vector_base: Word::from_i64(DEFAULT_INTERRUPT_VECTOR_BASE),
        }
    }

    /// Read a register. R0 always returns zero.
    pub fn read_reg(&self, idx: u8) -> Word {
        if idx == 0 {
            Word::ZERO
        } else {
            self.registers[idx as usize]
        }
    }

    /// Write to a register. Writes to R0 are silently discarded.
    pub fn write_reg(&mut self, idx: u8, val: Word) {
        if idx != 0 && (idx as usize) < NUM_REGISTERS {
            self.registers[idx as usize] = val;
        }
    }

    /// Advance PC by 1.
    pub fn advance_pc(&mut self) {
        let (new_pc, _) = arithmetic::add(self.pc, Word::from_i64(1));
        self.pc = new_pc;
    }

    /// Queue an interrupt request.
    pub fn request_interrupt(&mut self, number: u8) {
        self.interrupt_pending.push(number);
    }

    /// Check and dispatch pending interrupts.
    fn check_interrupts(&mut self) {
        if self.interrupt_enabled && !self.interrupt_pending.is_empty() {
            let irq = self.interrupt_pending.remove(0);
            self.interrupt_saved_pc = Some(self.pc);
            self.interrupt_enabled = false;
            let (addr, _) = arithmetic::add(self.interrupt_vector_base, Word::from_i64(irq as i64));
            self.pc = addr;
        }
    }

    /// Execute one instruction cycle: fetch, decode, execute.
    pub fn step(&mut self) -> Result<ExecuteResult, ExecuteError> {
        if self.halted {
            return Ok(ExecuteResult::Halt);
        }

        // Check for pending interrupts before fetching
        self.check_interrupts();

        // Fetch
        let word = self.memory.read(self.pc).map_err(execute::ExecuteError::MemoryError)?;

        // Decode
        let instr = decode::decode(word);

        // Execute
        let result = execute::execute(self, instr)?;
        self.cycle_count += 1;

        Ok(result)
    }

    /// Run until halt or error.
    pub fn run(&mut self) -> Result<(), ExecuteError> {
        loop {
            match self.step()? {
                ExecuteResult::Halt => return Ok(()),
                ExecuteResult::Continue => {}
            }
        }
    }

    /// Load a program (slice of Words) starting at address 0.
    pub fn load_program(&mut self, program: &[Word]) {
        self.memory.load_program(Word::ZERO, program);
    }

    /// Reset all registers, PC, and flags. Memory is preserved.
    pub fn reset(&mut self) {
        self.registers = [Word::ZERO; 27];
        self.pc = Word::ZERO;
        self.condition = Trit::Z;
        self.overflow = Trit::Z;
        self.fp_exception = Trit::Z;
        self.halted = false;
        self.cycle_count = 0;
        self.interrupt_enabled = false;
        self.interrupt_pending.clear();
        self.interrupt_saved_pc = None;
        self.interrupt_vector_base = Word::from_i64(DEFAULT_INTERRUPT_VECTOR_BASE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::decode::encode;
    use crate::instruction::Instruction;

    fn make_cpu() -> Cpu {
        Cpu::new(DEFAULT_MEMORY_SIZE)
    }

    #[test]
    fn test_simple_addition() {
        // LOADI R4, 5; LOADI R5, 3; ADD R6, R4, R5; HALT
        let program = vec![
            encode(&Instruction::Loadi { rd: 4, imm: 5 }),
            encode(&Instruction::Loadi { rd: 5, imm: 3 }),
            encode(&Instruction::Add { rd: 6, rs1: 4, rs2: 5 }),
            encode(&Instruction::Halt),
        ];

        let mut cpu = make_cpu();
        cpu.load_program(&program);
        cpu.run().unwrap();

        assert_eq!(cpu.read_reg(6).to_i64(), 8, "R6 should be 5 + 3 = 8");
        assert_eq!(cpu.read_reg(4).to_i64(), 5);
        assert_eq!(cpu.read_reg(5).to_i64(), 3);
        assert!(cpu.halted);
    }

    #[test]
    fn test_r0_hardwired_zero() {
        // Try to write to R0 via LOADI R0, 42; then read it
        let program = vec![
            encode(&Instruction::Loadi { rd: 0, imm: 42 }),
            encode(&Instruction::Halt),
        ];

        let mut cpu = make_cpu();
        cpu.load_program(&program);
        cpu.run().unwrap();

        assert_eq!(cpu.read_reg(0).to_i64(), 0, "R0 should always be zero");
    }

    #[test]
    fn test_memory_store_load() {
        // LOADI R4, 42; STORE R0, R4, imm=100; LOAD R5, R0, imm=100; HALT
        // Store R4 (42) to address 0 + 100 = 100, then load it back into R5
        let program = vec![
            encode(&Instruction::Loadi { rd: 4, imm: 42 }),
            encode(&Instruction::Store { rs1: 0, rs2: 4, imm: 100 }),
            encode(&Instruction::Load { rd: 5, rs1: 0, imm: 100 }),
            encode(&Instruction::Halt),
        ];

        let mut cpu = make_cpu();
        cpu.load_program(&program);
        cpu.run().unwrap();

        assert_eq!(cpu.read_reg(5).to_i64(), 42, "R5 should be 42 (loaded from memory)");
    }

    #[test]
    fn test_branch_taken() {
        // LOADI R4, 5; LOADI R5, 5; CMP R4, R5; BEQ _, +2; LOADI R6, 99; HALT; LOADI R6, 42; HALT
        // After CMP(5,5) condition=Z, BEQ should jump +2 (to addr 5), skip LOADI R6,99
        let program = vec![
            encode(&Instruction::Loadi { rd: 4, imm: 5 }),      // 0
            encode(&Instruction::Loadi { rd: 5, imm: 5 }),      // 1
            encode(&Instruction::Cmp { rs1: 4, rs2: 5 }),       // 2
            encode(&Instruction::Beq { rs1: 0, imm: 2 }),       // 3: branch to 3+2=5
            encode(&Instruction::Loadi { rd: 6, imm: 99 }),     // 4: should be skipped
            encode(&Instruction::Loadi { rd: 6, imm: 42 }),     // 5: should execute
            encode(&Instruction::Halt),                          // 6
        ];

        let mut cpu = make_cpu();
        cpu.load_program(&program);
        cpu.run().unwrap();

        assert_eq!(cpu.read_reg(6).to_i64(), 42, "R6 should be 42 (branch should skip 99)");
    }

    #[test]
    fn test_branch_not_taken() {
        // LOADI R4, 5; LOADI R5, 3; CMP R4, R5; BEQ _, +2; LOADI R6, 99; HALT
        // After CMP(5,3) condition=P (greater), BEQ should NOT be taken
        let program = vec![
            encode(&Instruction::Loadi { rd: 4, imm: 5 }),      // 0
            encode(&Instruction::Loadi { rd: 5, imm: 3 }),      // 1
            encode(&Instruction::Cmp { rs1: 4, rs2: 5 }),       // 2
            encode(&Instruction::Beq { rs1: 0, imm: 2 }),       // 3: not taken
            encode(&Instruction::Loadi { rd: 6, imm: 99 }),     // 4: should execute
            encode(&Instruction::Halt),                          // 5
        ];

        let mut cpu = make_cpu();
        cpu.load_program(&program);
        cpu.run().unwrap();

        assert_eq!(cpu.read_reg(6).to_i64(), 99, "R6 should be 99 (branch not taken)");
    }

    #[test]
    fn test_jal_return_address() {
        // JAL R1, +3 at addr 0 -> saves return addr 1 in R1, jumps to addr 3
        // addr 1: LOADI R6, 99 (skipped)
        // addr 2: HALT (skipped)
        // addr 3: LOADI R6, 42; HALT
        let program = vec![
            encode(&Instruction::Jal { rd: 1, imm: 3 }),        // 0: R1=1, PC=3
            encode(&Instruction::Loadi { rd: 6, imm: 99 }),     // 1: skipped
            encode(&Instruction::Halt),                          // 2: skipped
            encode(&Instruction::Loadi { rd: 6, imm: 42 }),     // 3
            encode(&Instruction::Halt),                          // 4
        ];

        let mut cpu = make_cpu();
        cpu.load_program(&program);
        cpu.run().unwrap();

        assert_eq!(cpu.read_reg(1).to_i64(), 1, "R1 should be return address (1)");
        assert_eq!(cpu.read_reg(6).to_i64(), 42, "R6 should be 42");
    }

    #[test]
    fn test_subtraction_and_comparison() {
        let program = vec![
            encode(&Instruction::Loadi { rd: 4, imm: 10 }),
            encode(&Instruction::Loadi { rd: 5, imm: 3 }),
            encode(&Instruction::Sub { rd: 6, rs1: 4, rs2: 5 }),
            encode(&Instruction::Halt),
        ];

        let mut cpu = make_cpu();
        cpu.load_program(&program);
        cpu.run().unwrap();

        assert_eq!(cpu.read_reg(6).to_i64(), 7, "R6 should be 10 - 3 = 7");
    }

    #[test]
    fn test_addi() {
        let program = vec![
            encode(&Instruction::Loadi { rd: 4, imm: 10 }),
            encode(&Instruction::Addi { rd: 5, rs1: 4, imm: 7 }),
            encode(&Instruction::Halt),
        ];

        let mut cpu = make_cpu();
        cpu.load_program(&program);
        cpu.run().unwrap();

        assert_eq!(cpu.read_reg(5).to_i64(), 17, "R5 should be 10 + 7 = 17");
    }

    #[test]
    fn test_neg() {
        let program = vec![
            encode(&Instruction::Loadi { rd: 4, imm: 42 }),
            encode(&Instruction::Neg { rd: 5, rs1: 4 }),
            encode(&Instruction::Halt),
        ];

        let mut cpu = make_cpu();
        cpu.load_program(&program);
        cpu.run().unwrap();

        assert_eq!(cpu.read_reg(5).to_i64(), -42, "R5 should be -42");
    }

    #[test]
    fn test_cmpi() {
        let program = vec![
            encode(&Instruction::Loadi { rd: 4, imm: 5 }),
            encode(&Instruction::Cmpi { rs1: 4, imm: 5 }),
            encode(&Instruction::Beq { rs1: 0, imm: 2 }),  // addr 2, jump to 4
            encode(&Instruction::Loadi { rd: 6, imm: 99 }),
            encode(&Instruction::Loadi { rd: 6, imm: 42 }),
            encode(&Instruction::Halt),
        ];

        let mut cpu = make_cpu();
        cpu.load_program(&program);
        cpu.run().unwrap();

        assert_eq!(cpu.read_reg(6).to_i64(), 42);
    }

    #[test]
    fn test_jalr() {
        // LOADI R4, 4; JALR R1, R4, 0 -> PC=4, R1=1
        let program = vec![
            encode(&Instruction::Loadi { rd: 4, imm: 4 }),      // 0
            encode(&Instruction::Jalr { rd: 1, rs1: 4, imm: 0 }), // 1: R1=2, PC=4
            encode(&Instruction::Loadi { rd: 6, imm: 99 }),     // 2: skipped
            encode(&Instruction::Halt),                          // 3: skipped
            encode(&Instruction::Loadi { rd: 6, imm: 42 }),     // 4
            encode(&Instruction::Halt),                          // 5
        ];

        let mut cpu = make_cpu();
        cpu.load_program(&program);
        cpu.run().unwrap();

        assert_eq!(cpu.read_reg(1).to_i64(), 2, "R1 should be return address (2)");
        assert_eq!(cpu.read_reg(6).to_i64(), 42);
    }

    #[test]
    fn test_nop() {
        let program = vec![
            encode(&Instruction::Nop),
            encode(&Instruction::Nop),
            encode(&Instruction::Loadi { rd: 4, imm: 1 }),
            encode(&Instruction::Halt),
        ];

        let mut cpu = make_cpu();
        cpu.load_program(&program);
        cpu.run().unwrap();

        assert_eq!(cpu.read_reg(4).to_i64(), 1);
        assert_eq!(cpu.cycle_count, 4);
    }

    #[test]
    fn test_mul() {
        let program = vec![
            encode(&Instruction::Loadi { rd: 4, imm: 6 }),
            encode(&Instruction::Loadi { rd: 5, imm: 7 }),
            encode(&Instruction::Mul { rd: 6, rs1: 4, rs2: 5 }),
            encode(&Instruction::Halt),
        ];

        let mut cpu = make_cpu();
        cpu.load_program(&program);
        cpu.run().unwrap();

        assert_eq!(cpu.read_reg(6).to_i64(), 42);
    }

    #[test]
    fn test_fp_add() {
        // 5 + 3 = 8 via float
        let program = vec![
            encode(&Instruction::Loadi { rd: 4, imm: 5 }),
            encode(&Instruction::Loadi { rd: 5, imm: 3 }),
            encode(&Instruction::Fcvtif { rd: 4, rs1: 4 }),
            encode(&Instruction::Fcvtif { rd: 5, rs1: 5 }),
            encode(&Instruction::Fadd { rd: 6, rs1: 4, rs2: 5 }),
            encode(&Instruction::Fcvtfi { rd: 6, rs1: 6 }),
            encode(&Instruction::Halt),
        ];
        let mut cpu = make_cpu();
        cpu.load_program(&program);
        cpu.run().unwrap();
        assert_eq!(cpu.read_reg(6).to_i64(), 8);
    }

    #[test]
    fn test_fp_mul() {
        // 6 * 7 = 42 via float
        let program = vec![
            encode(&Instruction::Loadi { rd: 4, imm: 6 }),
            encode(&Instruction::Loadi { rd: 5, imm: 7 }),
            encode(&Instruction::Fcvtif { rd: 4, rs1: 4 }),
            encode(&Instruction::Fcvtif { rd: 5, rs1: 5 }),
            encode(&Instruction::Fmul { rd: 6, rs1: 4, rs2: 5 }),
            encode(&Instruction::Fcvtfi { rd: 6, rs1: 6 }),
            encode(&Instruction::Halt),
        ];
        let mut cpu = make_cpu();
        cpu.load_program(&program);
        cpu.run().unwrap();
        assert_eq!(cpu.read_reg(6).to_i64(), 42);
    }

    #[test]
    fn test_fp_div() {
        // 10 / 2 = 5 via float
        let program = vec![
            encode(&Instruction::Loadi { rd: 4, imm: 10 }),
            encode(&Instruction::Loadi { rd: 5, imm: 2 }),
            encode(&Instruction::Fcvtif { rd: 4, rs1: 4 }),
            encode(&Instruction::Fcvtif { rd: 5, rs1: 5 }),
            encode(&Instruction::Fdiv { rd: 6, rs1: 4, rs2: 5 }),
            encode(&Instruction::Fcvtfi { rd: 6, rs1: 6 }),
            encode(&Instruction::Halt),
        ];
        let mut cpu = make_cpu();
        cpu.load_program(&program);
        cpu.run().unwrap();
        assert_eq!(cpu.read_reg(6).to_i64(), 5);
    }

    #[test]
    fn test_fp_neg() {
        // Negate a float, verify sign flips
        let program = vec![
            encode(&Instruction::Loadi { rd: 4, imm: 7 }),
            encode(&Instruction::Fcvtif { rd: 4, rs1: 4 }),
            encode(&Instruction::Fneg { rd: 5, rs1: 4 }),
            encode(&Instruction::Fcvtfi { rd: 5, rs1: 5 }),
            encode(&Instruction::Halt),
        ];
        let mut cpu = make_cpu();
        cpu.load_program(&program);
        cpu.run().unwrap();
        assert_eq!(cpu.read_reg(5).to_i64(), -7);
    }

    #[test]
    fn test_fp_cmp() {
        // Compare two floats, check condition trit
        let program = vec![
            encode(&Instruction::Loadi { rd: 4, imm: 3 }),
            encode(&Instruction::Loadi { rd: 5, imm: 5 }),
            encode(&Instruction::Fcvtif { rd: 4, rs1: 4 }),
            encode(&Instruction::Fcvtif { rd: 5, rs1: 5 }),
            encode(&Instruction::Fcmp { rs1: 4, rs2: 5 }),
            encode(&Instruction::Halt),
        ];
        let mut cpu = make_cpu();
        cpu.load_program(&program);
        cpu.run().unwrap();
        // 3 < 5, so condition should be N (negative)
        assert_eq!(cpu.condition, Trit::N);
    }

    #[test]
    fn test_mulh() {
        // Multiply two numbers that produce a product larger than 27 trits
        // 3^13 = 1594323 * 3 = 4782969
        // Full product = 4782969, which in balanced ternary is (3^14 - 3^13)/2...
        // Let's use simpler values: 1000 * 1000 = 1_000_000
        // 3^27 = 7625597484987, so the high word should be 0 for small products
        // Use larger: 100000 * 100000 = 10_000_000_000
        // 10_000_000_000 / 7625597484987 = ~1.3, so high = 1
        // Actually let's just test: 1 * 1 = 1, high = 0
        // And test with known values
        let program = vec![
            encode(&Instruction::Loadi { rd: 4, imm: 100 }),
            encode(&Instruction::Loadi { rd: 5, imm: 100 }),
            encode(&Instruction::Mulh { rd: 6, rs1: 4, rs2: 5 }),
            encode(&Instruction::Halt),
        ];
        let mut cpu = make_cpu();
        cpu.load_program(&program);
        cpu.run().unwrap();
        // 100 * 100 = 10000, which fits in 27 trits, so high word = 0
        assert_eq!(cpu.read_reg(6).to_i64(), 0);
    }

    #[test]
    fn test_abs_positive() {
        let program = vec![
            encode(&Instruction::Loadi { rd: 4, imm: 42 }),
            encode(&Instruction::Abs { rd: 5, rs1: 4 }),
            encode(&Instruction::Halt),
        ];
        let mut cpu = make_cpu();
        cpu.load_program(&program);
        cpu.run().unwrap();
        assert_eq!(cpu.read_reg(5).to_i64(), 42);
    }

    #[test]
    fn test_abs_negative() {
        let program = vec![
            encode(&Instruction::Loadi { rd: 4, imm: -42 }),
            encode(&Instruction::Abs { rd: 5, rs1: 4 }),
            encode(&Instruction::Halt),
        ];
        let mut cpu = make_cpu();
        cpu.load_program(&program);
        cpu.run().unwrap();
        assert_eq!(cpu.read_reg(5).to_i64(), 42);
    }

    #[test]
    fn test_subi() {
        let program = vec![
            encode(&Instruction::Loadi { rd: 4, imm: 10 }),
            encode(&Instruction::Subi { rd: 5, rs1: 4, imm: 3 }),
            encode(&Instruction::Halt),
        ];
        let mut cpu = make_cpu();
        cpu.load_program(&program);
        cpu.run().unwrap();
        assert_eq!(cpu.read_reg(5).to_i64(), 7, "R5 should be 10 - 3 = 7");
    }

    #[test]
    fn test_keyboard_mmio() {
        // Directly write the MMIO address to a register and test
        let mut cpu = make_cpu();
        // Push a key into the keyboard buffer
        cpu.io.push_key(65); // 'A'

        // Build program that loads from MMIO address
        // We need to load the address 65504 into a register
        // 65504 in balanced ternary... let's just store it via Word
        let kb_status_addr = Word::from_i64(65504);
        let kb_data_addr = Word::from_i64(65505);

        let program = vec![
            // R4 = KB_STATUS address (we'll write it to R4 via the register directly,
            // but that's cheating. Let's use LUI+ADDI)
            // Actually, let's just pre-set the register and use LOAD R5, R4, 0
            encode(&Instruction::Nop),  // placeholder
            encode(&Instruction::Load { rd: 5, rs1: 4, imm: 0 }), // R5 = mem[R4+0] = KB_STATUS
            encode(&Instruction::Load { rd: 6, rs1: 7, imm: 0 }), // R6 = mem[R7+0] = KB_DATA
            encode(&Instruction::Halt),
        ];
        cpu.load_program(&program);
        // Set R4 = 65504, R7 = 65505
        cpu.write_reg(4, kb_status_addr);
        cpu.write_reg(7, kb_data_addr);
        cpu.pc = Word::from_i64(1); // Skip the NOP, start at LOAD

        cpu.run().unwrap();

        // Status should be 1 (key available) -- but we read status first, then data
        assert_eq!(cpu.read_reg(5).to_i64(), 1, "KB_STATUS should be 1 (key available)");
        assert_eq!(cpu.read_reg(6).to_i64(), 65, "KB_DATA should be 65 ('A')");
    }

    #[test]
    fn test_ei_di() {
        let program = vec![
            encode(&Instruction::Ei),
            encode(&Instruction::Di),
            encode(&Instruction::Halt),
        ];
        let mut cpu = make_cpu();
        cpu.load_program(&program);

        // Step through EI
        cpu.step().unwrap();
        assert!(cpu.interrupt_enabled);

        // Step through DI
        cpu.step().unwrap();
        assert!(!cpu.interrupt_enabled);
    }

    #[test]
    fn test_blt_bgt() {
        // CMP 3, 5 => condition = N (less)
        // BLT should be taken, BGT should not
        let program = vec![
            encode(&Instruction::Loadi { rd: 4, imm: 3 }),      // 0
            encode(&Instruction::Loadi { rd: 5, imm: 5 }),      // 1
            encode(&Instruction::Cmp { rs1: 4, rs2: 5 }),       // 2
            encode(&Instruction::Blt { rs1: 0, imm: 2 }),       // 3: taken -> 5
            encode(&Instruction::Loadi { rd: 6, imm: 99 }),     // 4: skipped
            encode(&Instruction::Loadi { rd: 6, imm: 42 }),     // 5
            encode(&Instruction::Halt),                          // 6
        ];

        let mut cpu = make_cpu();
        cpu.load_program(&program);
        cpu.run().unwrap();

        assert_eq!(cpu.read_reg(6).to_i64(), 42);
    }
}
