use crate::AsmError;
use crate::labels::SymbolTable;
use crate::parser::{DirectiveNode, Operand};

#[derive(Debug, Clone, PartialEq)]
pub enum Section {
    Text,
    Data,
}

#[derive(Debug, Clone)]
pub enum DirectiveAction {
    SetSection(Section),
    SetOrigin(i64),
    EmitWord(i64),
    EmitBytes(Vec<i64>),
}

pub fn process_directive(
    node: &DirectiveNode,
    symbols: &SymbolTable,
) -> Result<DirectiveAction, AsmError> {
    match node.name.as_str() {
        ".text" => Ok(DirectiveAction::SetSection(Section::Text)),
        ".data" => Ok(DirectiveAction::SetSection(Section::Data)),

        ".org" => {
            if node.args.len() != 1 {
                return Err(AsmError::new(
                    ".org requires exactly one argument",
                    Some(node.line),
                ));
            }
            let addr = resolve_operand_value(&node.args[0], symbols, node.line)?;
            Ok(DirectiveAction::SetOrigin(addr))
        }

        ".word" => {
            if node.args.len() != 1 {
                return Err(AsmError::new(
                    ".word requires exactly one argument",
                    Some(node.line),
                ));
            }
            let val = resolve_operand_value(&node.args[0], symbols, node.line)?;
            Ok(DirectiveAction::EmitWord(val))
        }

        ".ascii" => {
            let s = node.string_arg.as_ref().ok_or_else(|| {
                AsmError::new(".ascii requires a string argument", Some(node.line))
            })?;
            let bytes: Vec<i64> = s.bytes().map(|b| b as i64).collect();
            Ok(DirectiveAction::EmitBytes(bytes))
        }

        other => Err(AsmError::new(
            format!("unknown directive: {other}"),
            Some(node.line),
        )),
    }
}

fn resolve_operand_value(
    operand: &Operand,
    symbols: &SymbolTable,
    line: usize,
) -> Result<i64, AsmError> {
    match operand {
        Operand::Immediate(n) => Ok(*n),
        Operand::LabelRef(name) => symbols
            .resolve(name)
            .ok_or_else(|| AsmError::new(format!("undefined symbol: '{name}'"), Some(line))),
        Operand::Register(_) => Err(AsmError::new(
            "expected a value, got a register",
            Some(line),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_text_directive() {
        let node = DirectiveNode {
            name: ".text".to_string(),
            args: vec![],
            string_arg: None,
            line: 1,
        };
        let st = SymbolTable::new();
        let action = process_directive(&node, &st).unwrap();
        assert!(matches!(action, DirectiveAction::SetSection(Section::Text)));
    }

    #[test]
    fn test_org_directive() {
        let node = DirectiveNode {
            name: ".org".to_string(),
            args: vec![Operand::Immediate(100)],
            string_arg: None,
            line: 1,
        };
        let st = SymbolTable::new();
        let action = process_directive(&node, &st).unwrap();
        assert!(matches!(action, DirectiveAction::SetOrigin(100)));
    }

    #[test]
    fn test_word_directive() {
        let node = DirectiveNode {
            name: ".word".to_string(),
            args: vec![Operand::Immediate(42)],
            string_arg: None,
            line: 1,
        };
        let st = SymbolTable::new();
        let action = process_directive(&node, &st).unwrap();
        assert!(matches!(action, DirectiveAction::EmitWord(42)));
    }

    #[test]
    fn test_ascii_directive() {
        let node = DirectiveNode {
            name: ".ascii".to_string(),
            args: vec![],
            string_arg: Some("Hi".to_string()),
            line: 1,
        };
        let st = SymbolTable::new();
        let action = process_directive(&node, &st).unwrap();
        match action {
            DirectiveAction::EmitBytes(bytes) => {
                assert_eq!(bytes, vec![72, 105]); // 'H'=72, 'i'=105
            }
            _ => panic!("expected EmitBytes"),
        }
    }
}
