pub mod lexer;
pub mod parser;
pub mod encoder;
pub mod labels;
pub mod directives;

pub use encoder::assemble;

use std::fmt;

/// Assembly error with optional line information.
#[derive(Debug, Clone)]
pub struct AsmError {
    pub message: String,
    pub line: Option<usize>,
}

impl AsmError {
    pub fn new(message: impl Into<String>, line: Option<usize>) -> Self {
        AsmError {
            message: message.into(),
            line,
        }
    }
}

impl fmt::Display for AsmError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.line {
            Some(line) => write!(f, "line {}: {}", line, self.message),
            None => write!(f, "{}", self.message),
        }
    }
}

impl std::error::Error for AsmError {}
