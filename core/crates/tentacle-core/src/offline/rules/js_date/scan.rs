//! Le découpage d'une date en MOTS, à la manière de V8 (`dateparser`) : des
//! nombres, cinq symboles, des mots (clés ou non), des blancs — tout le reste
//! est ignoré. La lecture elle-même vit dans `read.rs`.

use crate::text::is_js_whitespace;

/// Au-delà de neuf chiffres, V8 n'en lit plus la valeur.
const MAX_SIGNIFICANT_DIGITS: usize = 9;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Keyword {
    Invalid,
    MonthName,
    AmPm,
    TimeZoneName,
    TimeSeparator,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Token {
    /// `length` compte aussi les zéros de tête.
    Number {
        value: i32,
        length: usize,
    },
    /// `:` `-` `+` `.` `)`.
    Symbol(char),
    Keyword {
        kind: Keyword,
        value: i32,
        length: usize,
    },
    WhiteSpace,
    Unknown,
    End,
}

impl Token {
    pub(super) fn number(self) -> Option<i32> {
        if let Self::Number { value, .. } = self {
            Some(value)
        } else {
            None
        }
    }

    /// Un nombre d'exactement `length` chiffres.
    pub(super) fn fixed_number(self, length: usize) -> Option<i32> {
        match self {
            Self::Number { value, length: found } if found == length => Some(value),
            _ => None,
        }
    }

    /// `+` vaut 1, `-` vaut −1.
    pub(super) fn sign(self) -> Option<i32> {
        match self {
            Self::Symbol('+') => Some(1),
            Self::Symbol('-') => Some(-1),
            _ => None,
        }
    }

    pub(super) fn is_keyword_z(self) -> bool {
        matches!(
            self,
            Self::Keyword {
                kind: Keyword::TimeZoneName,
                value: 0,
                length: 1
            }
        )
    }

    pub(super) fn is_time_separator(self) -> bool {
        matches!(
            self,
            Self::Keyword {
                kind: Keyword::TimeSeparator,
                ..
            }
        )
    }
}

/// Les mots connus : trois lettres en minuscules (0 : pas de lettre), leur
/// genre, leur valeur. Un mois se reconnaît à son préfixe, quel que soit le
/// reste du mot (« Novembre ») ; les autres mots, entiers seulement.
const KEYWORDS: [([u8; 3], Keyword, i32); 27] = [
    (*b"jan", Keyword::MonthName, 1),
    (*b"feb", Keyword::MonthName, 2),
    (*b"mar", Keyword::MonthName, 3),
    (*b"apr", Keyword::MonthName, 4),
    (*b"may", Keyword::MonthName, 5),
    (*b"jun", Keyword::MonthName, 6),
    (*b"jul", Keyword::MonthName, 7),
    (*b"aug", Keyword::MonthName, 8),
    (*b"sep", Keyword::MonthName, 9),
    (*b"oct", Keyword::MonthName, 10),
    (*b"nov", Keyword::MonthName, 11),
    (*b"dec", Keyword::MonthName, 12),
    (*b"am\0", Keyword::AmPm, 0),
    (*b"pm\0", Keyword::AmPm, 12),
    (*b"ut\0", Keyword::TimeZoneName, 0),
    (*b"utc", Keyword::TimeZoneName, 0),
    (*b"z\0\0", Keyword::TimeZoneName, 0),
    (*b"gmt", Keyword::TimeZoneName, 0),
    (*b"cdt", Keyword::TimeZoneName, -5),
    (*b"cst", Keyword::TimeZoneName, -6),
    (*b"edt", Keyword::TimeZoneName, -4),
    (*b"est", Keyword::TimeZoneName, -5),
    (*b"mdt", Keyword::TimeZoneName, -6),
    (*b"mst", Keyword::TimeZoneName, -7),
    (*b"pdt", Keyword::TimeZoneName, -7),
    (*b"pst", Keyword::TimeZoneName, -8),
    (*b"t\0\0", Keyword::TimeSeparator, 0),
];

fn lookup(prefix: [u32; 3], length: usize) -> (Keyword, i32) {
    for (letters, kind, value) in KEYWORDS {
        let matches = prefix
            .iter()
            .zip(letters)
            .all(|(found, letter)| *found == u32::from(letter));
        if matches && (length <= 3 || kind == Keyword::MonthName) {
            return (kind, value);
        }
    }
    (Keyword::Invalid, 0)
}

/// Le lecteur de mots, avec un mot d'avance (`peek`).
pub(super) struct Scanner {
    units: Vec<u16>,
    position: usize,
    ahead: Token,
}

impl Scanner {
    pub(super) fn new(text: &str) -> Self {
        let mut scanner = Self {
            units: text.encode_utf16().collect(),
            position: 0,
            ahead: Token::End,
        };
        scanner.ahead = scanner.scan();
        scanner
    }

    pub(super) fn peek(&self) -> Token {
        self.ahead
    }

    pub(super) fn take(&mut self) -> Token {
        let current = self.ahead;
        self.ahead = self.scan();
        current
    }

    pub(super) fn skip_symbol(&mut self, symbol: char) -> bool {
        let found = self.ahead == Token::Symbol(symbol);
        if found {
            self.take();
        }
        found
    }

    /// L'unité courante ; 0 au bout — et un caractère nul VAUT la fin, comme dans V8.
    fn unit(&self) -> u16 {
        self.units.get(self.position).copied().unwrap_or(0)
    }

    fn is_whitespace(&self) -> bool {
        char::from_u32(u32::from(self.unit())).is_some_and(is_js_whitespace)
    }

    fn skip(&mut self, symbol: char) -> bool {
        let found = u32::from(self.unit()) == u32::from(symbol);
        if found {
            self.position += 1;
        }
        found
    }

    fn is_digit(&self) -> bool {
        (u16::from(b'0')..=u16::from(b'9')).contains(&self.unit())
    }

    fn read_number(&mut self) -> Token {
        let start = self.position;
        while self.unit() == u16::from(b'0') {
            self.position += 1;
        }
        let mut value: i32 = 0;
        let mut digits = 0;
        while self.is_digit() {
            if digits < MAX_SIGNIFICANT_DIGITS {
                value = value * 10 + i32::from(self.unit() - u16::from(b'0'));
            }
            digits += 1;
            self.position += 1;
        }
        Token::Number {
            value,
            length: self.position - start,
        }
    }

    fn read_word(&mut self) -> Token {
        let mut prefix = [0u32; 3];
        let mut length = 0;
        while self.unit() >= u16::from(b'A') && !self.is_whitespace() {
            if let Some(slot) = prefix.get_mut(length) {
                // La mise en minuscules de V8 : un bit, sans regarder si c'est une lettre.
                *slot = u32::from(self.unit()) | 0x20;
            }
            length += 1;
            self.position += 1;
        }
        let (kind, value) = lookup(prefix, length);
        Token::Keyword { kind, value, length }
    }

    /// Saute une parenthèse et ce qu'elle contient, parenthèses imbriquées comprises.
    fn skip_parentheses(&mut self) -> bool {
        if self.unit() != u16::from(b'(') {
            return false;
        }
        let mut balance = 0;
        loop {
            if self.unit() == u16::from(b')') {
                balance -= 1;
            } else if self.unit() == u16::from(b'(') {
                balance += 1;
            }
            self.position += 1;
            if balance <= 0 || self.unit() == 0 {
                return true;
            }
        }
    }

    fn scan(&mut self) -> Token {
        if self.unit() == 0 {
            return Token::End;
        }
        if self.is_digit() {
            return self.read_number();
        }
        for symbol in [':', '-', '+', '.', ')'] {
            if self.skip(symbol) {
                return Token::Symbol(symbol);
            }
        }
        if self.unit() >= u16::from(b'A') && !self.is_whitespace() {
            return self.read_word();
        }
        if self.is_whitespace() {
            self.position += 1;
            return Token::WhiteSpace;
        }
        if !self.skip_parentheses() {
            self.position += 1;
        }
        Token::Unknown
    }
}
