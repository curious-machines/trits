use std::collections::HashMap;
use std::collections::VecDeque;
use trit_core::Word;

/// MMIO address constants for keyboard input.
pub const MMIO_KB_STATUS: i64 = 65504;
pub const MMIO_KB_DATA: i64 = 65505;
pub const MMIO_KB_INTERRUPT: i64 = 65506;

/// I/O controller for the ternary processor.
pub struct IoController {
    ports: HashMap<i64, Word>,
    pub keyboard_buffer: VecDeque<i64>,
    pub keyboard_interrupt_enabled: bool,
}

impl IoController {
    /// Create a new I/O controller with no ports.
    pub fn new() -> IoController {
        IoController {
            ports: HashMap::new(),
            keyboard_buffer: VecDeque::new(),
            keyboard_interrupt_enabled: false,
        }
    }

    /// Read from an I/O port. Returns ZERO if port has not been written.
    pub fn read(&self, port: Word) -> Word {
        let key = port.to_i64();
        self.ports.get(&key).copied().unwrap_or(Word::ZERO)
    }

    /// Write to an I/O port.
    pub fn write(&mut self, port: Word, value: Word) {
        let key = port.to_i64();
        self.ports.insert(key, value);
    }

    /// Push a key press into the keyboard buffer.
    pub fn push_key(&mut self, keycode: i64) {
        self.keyboard_buffer.push_back(keycode);
    }

    /// Read the keyboard status: 1 (P) if a key is available, 0 (Z) if not.
    pub fn keyboard_status(&self) -> Word {
        if self.keyboard_buffer.is_empty() {
            Word::ZERO
        } else {
            Word::from_i64(1)
        }
    }

    /// Read and consume the next key from the keyboard buffer.
    pub fn keyboard_read(&mut self) -> Word {
        if let Some(key) = self.keyboard_buffer.pop_front() {
            Word::from_i64(key)
        } else {
            Word::ZERO
        }
    }
}

impl Default for IoController {
    fn default() -> Self {
        Self::new()
    }
}
