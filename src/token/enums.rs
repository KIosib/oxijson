#[derive(Debug)]
pub struct Token {
    kind: TokenKind,
    coordinate: Coordinate,
}

#[derive(Debug, PartialEq)]
pub enum TokenKind {
    OpenBrace,
    CloseBrace,
    OpenBracket,
    CloseBracket,
    Colon,
    Comma,
    True,
    False,
    Null,
    Numeral,
    String,
    InvalidToken(InvalidToken),
}

#[derive(Debug, PartialEq)]
pub enum InvalidToken {
    InvalidCharacter,
}

#[derive(Debug, Clone, Copy)]
pub struct Coordinate {
    index: usize,
    run: usize,
}
