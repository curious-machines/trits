use crate::AsmError;
use crate::lexer::{Token, TokenWithSpan};

#[derive(Debug, Clone)]
pub enum Statement {
    Label(String),
    Instruction(InstrNode),
    Directive(DirectiveNode),
}

#[derive(Debug, Clone)]
pub struct InstrNode {
    pub mnemonic: String,
    pub operands: Vec<Operand>,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub enum Operand {
    Register(u8),
    Immediate(i64),
    LabelRef(String),
}

#[derive(Debug, Clone)]
pub struct DirectiveNode {
    pub name: String,
    pub args: Vec<Operand>,
    pub string_arg: Option<String>,
    pub line: usize,
}

pub fn parse(tokens: &[TokenWithSpan]) -> Result<Vec<Statement>, AsmError> {
    let mut statements = Vec::new();
    let mut i = 0;

    while i < tokens.len() {
        match &tokens[i].token {
            Token::Newline => {
                i += 1;
                continue;
            }
            Token::Eof => break,

            Token::Label(name) => {
                statements.push(Statement::Label(name.clone()));
                i += 1;
                // A label can be followed by an instruction on the same line
                continue;
            }

            Token::Directive(name) => {
                let line = tokens[i].line;
                let dir_name = name.clone();
                i += 1;

                let mut args = Vec::new();
                let mut string_arg = None;

                // Parse directive arguments until newline/eof
                while i < tokens.len() && !matches!(tokens[i].token, Token::Newline | Token::Eof) {
                    match &tokens[i].token {
                        Token::Number(n) => {
                            args.push(Operand::Immediate(*n));
                            i += 1;
                        }
                        Token::LabelRef(s) => {
                            args.push(Operand::LabelRef(s.clone()));
                            i += 1;
                        }
                        Token::Register(r) => {
                            args.push(Operand::Register(*r));
                            i += 1;
                        }
                        Token::StringLiteral(s) => {
                            string_arg = Some(s.clone());
                            i += 1;
                        }
                        Token::Comma => {
                            i += 1;
                        }
                        _ => {
                            return Err(AsmError::new(
                                format!("unexpected token in directive: {:?}", tokens[i].token),
                                Some(line),
                            ));
                        }
                    }
                }

                statements.push(Statement::Directive(DirectiveNode {
                    name: dir_name,
                    args,
                    string_arg,
                    line,
                }));
            }

            Token::Mnemonic(name) => {
                let line = tokens[i].line;
                let mnemonic = name.clone();
                i += 1;

                let mut operands = Vec::new();

                // Parse operands until newline/eof
                while i < tokens.len() && !matches!(tokens[i].token, Token::Newline | Token::Eof) {
                    match &tokens[i].token {
                        Token::Register(r) => {
                            operands.push(Operand::Register(*r));
                            i += 1;
                        }
                        Token::Number(n) => {
                            operands.push(Operand::Immediate(*n));
                            i += 1;
                        }
                        Token::LabelRef(s) => {
                            operands.push(Operand::LabelRef(s.clone()));
                            i += 1;
                        }
                        Token::Comma => {
                            i += 1;
                        }
                        _ => {
                            return Err(AsmError::new(
                                format!("unexpected token in instruction: {:?}", tokens[i].token),
                                Some(line),
                            ));
                        }
                    }
                }

                statements.push(Statement::Instruction(InstrNode {
                    mnemonic,
                    operands,
                    line,
                }));
            }

            _ => {
                return Err(AsmError::new(
                    format!("unexpected token: {:?}", tokens[i].token),
                    Some(tokens[i].line),
                ));
            }
        }
    }

    Ok(statements)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::tokenize;

    #[test]
    fn test_parse_instruction() {
        let tokens = tokenize("ADD R6, R4, R5").unwrap();
        let stmts = parse(&tokens).unwrap();
        assert_eq!(stmts.len(), 1);
        match &stmts[0] {
            Statement::Instruction(node) => {
                assert_eq!(node.mnemonic, "ADD");
                assert_eq!(node.operands.len(), 3);
            }
            _ => panic!("expected instruction"),
        }
    }

    #[test]
    fn test_parse_label_and_instruction() {
        let tokens = tokenize("start: HALT").unwrap();
        let stmts = parse(&tokens).unwrap();
        assert_eq!(stmts.len(), 2);
        assert!(matches!(&stmts[0], Statement::Label(s) if s == "start"));
        assert!(matches!(&stmts[1], Statement::Instruction(_)));
    }

    #[test]
    fn test_parse_directive() {
        let tokens = tokenize(".word 42").unwrap();
        let stmts = parse(&tokens).unwrap();
        assert_eq!(stmts.len(), 1);
        match &stmts[0] {
            Statement::Directive(node) => {
                assert_eq!(node.name, ".word");
                assert_eq!(node.args.len(), 1);
            }
            _ => panic!("expected directive"),
        }
    }
}
