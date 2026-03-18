use std::fmt;
use trit_core::Word;

/// Memory error types.
#[derive(Debug)]
pub enum MemoryError {
    OutOfBounds(i64),
    NegativeAddress(i64),
}

impl fmt::Display for MemoryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MemoryError::OutOfBounds(addr) => write!(f, "memory address out of bounds: {addr}"),
            MemoryError::NegativeAddress(addr) => write!(f, "negative memory address: {addr}"),
        }
    }
}

/// Word-addressable memory for the ternary processor.
pub struct Memory {
    data: Vec<Word>,
    size: usize,
}

impl Memory {
    /// Create a new memory with `size` words, all initialized to zero.
    pub fn new(size: usize) -> Memory {
        Memory {
            data: vec![Word::ZERO; size],
            size,
        }
    }

    /// Get the memory size in words.
    pub fn size(&self) -> usize {
        self.size
    }

    /// Convert a Word address to a usize index, with bounds checking.
    fn addr_to_index(&self, addr: Word) -> Result<usize, MemoryError> {
        let a = addr.to_i64();
        if a < 0 {
            return Err(MemoryError::NegativeAddress(a));
        }
        let idx = a as usize;
        if idx >= self.size {
            return Err(MemoryError::OutOfBounds(a));
        }
        Ok(idx)
    }

    /// Read a word from memory at the given address.
    pub fn read(&self, addr: Word) -> Result<Word, MemoryError> {
        let idx = self.addr_to_index(addr)?;
        Ok(self.data[idx])
    }

    /// Write a word to memory at the given address.
    pub fn write(&mut self, addr: Word, value: Word) -> Result<(), MemoryError> {
        let idx = self.addr_to_index(addr)?;
        self.data[idx] = value;
        Ok(())
    }

    /// Load a program (slice of words) starting at the given address.
    pub fn load_program(&mut self, start: Word, program: &[Word]) {
        let start_idx = start.to_i64() as usize;
        for (i, &word) in program.iter().enumerate() {
            let idx = start_idx + i;
            if idx < self.size {
                self.data[idx] = word;
            }
        }
    }

    /// Reset all memory to zero.
    pub fn clear(&mut self) {
        for w in self.data.iter_mut() {
            *w = Word::ZERO;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_memory_is_zero() {
        let mem = Memory::new(100);
        assert_eq!(mem.read(Word::from_i64(0)).unwrap(), Word::ZERO);
        assert_eq!(mem.read(Word::from_i64(99)).unwrap(), Word::ZERO);
    }

    #[test]
    fn test_read_write() {
        let mut mem = Memory::new(100);
        let val = Word::from_i64(42);
        mem.write(Word::from_i64(10), val).unwrap();
        assert_eq!(mem.read(Word::from_i64(10)).unwrap(), val);
    }

    #[test]
    fn test_out_of_bounds() {
        let mem = Memory::new(100);
        assert!(mem.read(Word::from_i64(100)).is_err());
        assert!(mem.read(Word::from_i64(1000)).is_err());
    }

    #[test]
    fn test_negative_address() {
        let mem = Memory::new(100);
        assert!(mem.read(Word::from_i64(-1)).is_err());
    }

    #[test]
    fn test_load_program() {
        let mut mem = Memory::new(100);
        let prog = vec![Word::from_i64(1), Word::from_i64(2), Word::from_i64(3)];
        mem.load_program(Word::from_i64(10), &prog);
        assert_eq!(mem.read(Word::from_i64(10)).unwrap().to_i64(), 1);
        assert_eq!(mem.read(Word::from_i64(11)).unwrap().to_i64(), 2);
        assert_eq!(mem.read(Word::from_i64(12)).unwrap().to_i64(), 3);
    }
}
