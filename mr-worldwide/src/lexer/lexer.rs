#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Select,
    Number(i64),
    Semicolon,
    EOF,
}

pub struct Lexer {
    input: Vec<char>,
    pos: usize,
}
