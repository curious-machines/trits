use std::collections::HashMap;
use crate::AsmError;

/// Symbol table for label resolution.
pub struct SymbolTable {
    symbols: HashMap<String, i64>,
}

impl SymbolTable {
    pub fn new() -> SymbolTable {
        SymbolTable {
            symbols: HashMap::new(),
        }
    }

    /// Define a symbol. Returns an error if it is already defined.
    pub fn define(&mut self, name: &str, address: i64) -> Result<(), AsmError> {
        if self.symbols.contains_key(name) {
            return Err(AsmError::new(
                format!("symbol '{name}' is already defined"),
                None,
            ));
        }
        self.symbols.insert(name.to_string(), address);
        Ok(())
    }

    /// Resolve a symbol name to its address.
    pub fn resolve(&self, name: &str) -> Option<i64> {
        self.symbols.get(name).copied()
    }
}

impl Default for SymbolTable {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_define_and_resolve() {
        let mut st = SymbolTable::new();
        st.define("foo", 42).unwrap();
        assert_eq!(st.resolve("foo"), Some(42));
        assert_eq!(st.resolve("bar"), None);
    }

    #[test]
    fn test_redefinition_error() {
        let mut st = SymbolTable::new();
        st.define("foo", 42).unwrap();
        assert!(st.define("foo", 100).is_err());
    }
}
