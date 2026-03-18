use crate::AsmError;

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Mnemonic(String),
    Register(u8),
    Number(i64),
    Label(String),
    LabelRef(String),
    Directive(String),
    StringLiteral(String),
    Comma,
    Newline,
    Eof,
}

#[derive(Debug, Clone)]
pub struct TokenWithSpan {
    pub token: Token,
    pub line: usize,
    pub col: usize,
}

/// Parse a register name (case-insensitive). Returns Some(index) for R0-R26 and aliases.
fn parse_register(name: &str) -> Option<u8> {
    let upper = name.to_ascii_uppercase();
    match upper.as_str() {
        "ZERO" => Some(0),
        "RA" => Some(1),
        "SP" => Some(2),
        "FP" => Some(3),
        "GP" => Some(26),
        _ => {
            if upper.starts_with('R') {
                let num_str = &upper[1..];
                if let Ok(n) = num_str.parse::<u8>() {
                    if n <= 26 {
                        return Some(n);
                    }
                }
            }
            None
        }
    }
}

/// Parse a balanced ternary literal like "0tPNZ".
fn parse_ternary(s: &str) -> Result<i64, String> {
    let digits = &s[2..]; // skip "0t"
    if digits.is_empty() {
        return Err("empty ternary literal".to_string());
    }
    let mut value: i64 = 0;
    // Digits are MST first (like reading left to right)
    for ch in digits.chars() {
        value *= 3;
        match ch.to_ascii_uppercase() {
            'P' => value += 1,
            'Z' | '0' => {}
            'N' => value -= 1,
            _ => return Err(format!("invalid ternary digit: '{ch}'")),
        }
    }
    Ok(value)
}

/// Parse a number literal: decimal, ternary (0t...), or hex (0x...).
fn parse_number(s: &str) -> Result<i64, String> {
    if s.len() >= 2 {
        let prefix = s[..2].to_ascii_lowercase();
        if prefix == "0t" {
            return parse_ternary(s);
        }
        if prefix == "0x" {
            return i64::from_str_radix(&s[2..], 16)
                .map_err(|e| format!("invalid hex literal: {e}"));
        }
    }
    s.parse::<i64>()
        .map_err(|e| format!("invalid number: {e}"))
}

/// Known mnemonics.
const MNEMONICS: &[&str] = &[
    "ADD", "SUB", "MUL", "DIV", "MOD", "NEG", "CMP",
    "TMIN", "TMAX", "TCONS", "TANY", "TSUM", "TMUL", "TNOT", "TSHIFT", "TINV",
    "SHL", "SHR", "SHRL", "ROTL", "ROTR",
    "LOAD", "LOADH", "LOADB",
    "STORE", "STOREH", "STOREB",
    "BEQ", "BNE", "BLT", "BGT", "BLE", "BGE",
    "JUMP", "JAL", "JALR",
    "LOADI", "LUI", "AUIPC", "ADDI", "CMPI",
    "NOP", "HALT",
    "IOREAD", "IOWRITE",
    // Floating point
    "FADD", "FSUB", "FMUL", "FDIV", "FSQRT", "FNEG", "FCMP", "FCVTIF", "FCVTFI",
    // Additional ALU
    "MULH", "ABS", "SUBI",
    // Interrupts
    "IRET", "EI", "DI", "TRAP",
    // Pseudo-instructions
    "LI", "MOV", "RET", "CALL",
];

fn is_mnemonic(name: &str) -> bool {
    let upper = name.to_ascii_uppercase();
    MNEMONICS.iter().any(|&m| m == upper)
}

pub fn tokenize(source: &str) -> Result<Vec<TokenWithSpan>, AsmError> {
    let mut tokens = Vec::new();

    for (line_idx, line) in source.lines().enumerate() {
        let line_num = line_idx + 1;
        // Strip comment
        let line = if let Some(pos) = line.find(';') {
            &line[..pos]
        } else {
            line
        };

        let chars: Vec<char> = line.chars().collect();
        let len = chars.len();
        let mut i = 0;

        while i < len {
            let ch = chars[i];

            // Skip whitespace
            if ch.is_ascii_whitespace() {
                i += 1;
                continue;
            }

            let col = i + 1;

            // Comma
            if ch == ',' {
                tokens.push(TokenWithSpan {
                    token: Token::Comma,
                    line: line_num,
                    col,
                });
                i += 1;
                continue;
            }

            // String literal
            if ch == '"' {
                i += 1;
                let mut s = String::new();
                while i < len && chars[i] != '"' {
                    if chars[i] == '\\' && i + 1 < len {
                        i += 1;
                        match chars[i] {
                            'n' => s.push('\n'),
                            '\\' => s.push('\\'),
                            '"' => s.push('"'),
                            't' => s.push('\t'),
                            'r' => s.push('\r'),
                            '0' => s.push('\0'),
                            other => {
                                return Err(AsmError::new(
                                    format!("unknown escape sequence: \\{other}"),
                                    Some(line_num),
                                ));
                            }
                        }
                    } else {
                        s.push(chars[i]);
                    }
                    i += 1;
                }
                if i >= len {
                    return Err(AsmError::new("unterminated string literal", Some(line_num)));
                }
                i += 1; // skip closing quote
                tokens.push(TokenWithSpan {
                    token: Token::StringLiteral(s),
                    line: line_num,
                    col,
                });
                continue;
            }

            // Directive (starts with '.')
            if ch == '.' {
                let start = i;
                i += 1;
                while i < len && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                    i += 1;
                }
                let name: String = chars[start..i].iter().collect();
                tokens.push(TokenWithSpan {
                    token: Token::Directive(name.to_ascii_lowercase()),
                    line: line_num,
                    col,
                });
                continue;
            }

            // Number: starts with digit, or '-' followed by digit
            if ch.is_ascii_digit() || (ch == '-' && i + 1 < len && chars[i + 1].is_ascii_digit()) {
                let start = i;
                if ch == '-' {
                    i += 1;
                }
                // Check for 0t or 0x prefix
                if i + 1 < len && chars[i] == '0' && (chars[i + 1] == 't' || chars[i + 1] == 'T' || chars[i + 1] == 'x' || chars[i + 1] == 'X') {
                    i += 2; // skip prefix
                    while i < len && (chars[i].is_ascii_alphanumeric()) {
                        i += 1;
                    }
                } else {
                    while i < len && chars[i].is_ascii_digit() {
                        i += 1;
                    }
                }
                let num_str: String = chars[start..i].iter().collect();
                let value = parse_number(&num_str)
                    .map_err(|e| AsmError::new(e, Some(line_num)))?;
                tokens.push(TokenWithSpan {
                    token: Token::Number(value),
                    line: line_num,
                    col,
                });
                continue;
            }

            // Identifier: label, register, mnemonic, or label ref
            if ch.is_ascii_alphabetic() || ch == '_' {
                let start = i;
                while i < len && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                    i += 1;
                }
                let name: String = chars[start..i].iter().collect();

                // Check if followed by ':'  -> label definition
                if i < len && chars[i] == ':' {
                    i += 1; // consume ':'
                    tokens.push(TokenWithSpan {
                        token: Token::Label(name),
                        line: line_num,
                        col,
                    });
                    continue;
                }

                // Check if it's a register name
                if let Some(reg) = parse_register(&name) {
                    tokens.push(TokenWithSpan {
                        token: Token::Register(reg),
                        line: line_num,
                        col,
                    });
                    continue;
                }

                // Check if it's a known mnemonic
                if is_mnemonic(&name) {
                    tokens.push(TokenWithSpan {
                        token: Token::Mnemonic(name.to_ascii_uppercase()),
                        line: line_num,
                        col,
                    });
                    continue;
                }

                // Otherwise it's a label reference
                tokens.push(TokenWithSpan {
                    token: Token::LabelRef(name),
                    line: line_num,
                    col,
                });
                continue;
            }

            return Err(AsmError::new(
                format!("unexpected character: '{ch}'"),
                Some(line_num),
            ));
        }

        // Emit newline at end of each source line (helps parser with statement boundaries)
        tokens.push(TokenWithSpan {
            token: Token::Newline,
            line: line_num,
            col: len + 1,
        });
    }

    tokens.push(TokenWithSpan {
        token: Token::Eof,
        line: source.lines().count() + 1,
        col: 1,
    });

    Ok(tokens)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_tokens() {
        let tokens = tokenize("LOADI R4, 10").unwrap();
        assert!(matches!(&tokens[0].token, Token::Mnemonic(s) if s == "LOADI"));
        assert!(matches!(&tokens[1].token, Token::Register(4)));
        assert!(matches!(&tokens[2].token, Token::Comma));
        assert!(matches!(&tokens[3].token, Token::Number(10)));
    }

    #[test]
    fn test_label() {
        let tokens = tokenize("start: HALT").unwrap();
        assert!(matches!(&tokens[0].token, Token::Label(s) if s == "start"));
        assert!(matches!(&tokens[1].token, Token::Mnemonic(s) if s == "HALT"));
    }

    #[test]
    fn test_ternary_number() {
        let tokens = tokenize("LOADI R4, 0tPNZ").unwrap();
        // PNZ = 1*9 + (-1)*3 + 0 = 6
        assert!(matches!(&tokens[3].token, Token::Number(6)));
    }

    #[test]
    fn test_hex_number() {
        let tokens = tokenize("LOADI R4, 0xFF").unwrap();
        assert!(matches!(&tokens[3].token, Token::Number(255)));
    }

    #[test]
    fn test_negative_number() {
        let tokens = tokenize("LOADI R4, -17").unwrap();
        assert!(matches!(&tokens[3].token, Token::Number(-17)));
    }

    #[test]
    fn test_comment() {
        let tokens = tokenize("HALT ; this is a comment").unwrap();
        assert!(matches!(&tokens[0].token, Token::Mnemonic(s) if s == "HALT"));
        assert!(matches!(&tokens[1].token, Token::Newline));
    }

    #[test]
    fn test_directive() {
        let tokens = tokenize(".word 42").unwrap();
        assert!(matches!(&tokens[0].token, Token::Directive(s) if s == ".word"));
        assert!(matches!(&tokens[1].token, Token::Number(42)));
    }

    #[test]
    fn test_string_literal() {
        let tokens = tokenize(".ascii \"Hello\"").unwrap();
        assert!(matches!(&tokens[1].token, Token::StringLiteral(s) if s == "Hello"));
    }

    #[test]
    fn test_register_aliases() {
        let tokens = tokenize("ADD ZERO, RA, SP").unwrap();
        assert!(matches!(&tokens[1].token, Token::Register(0)));
        assert!(matches!(&tokens[3].token, Token::Register(1)));
        assert!(matches!(&tokens[5].token, Token::Register(2)));
    }

    #[test]
    fn test_label_ref() {
        let tokens = tokenize("BEQ R0, loop").unwrap();
        assert!(matches!(&tokens[3].token, Token::LabelRef(s) if s == "loop"));
    }
}
