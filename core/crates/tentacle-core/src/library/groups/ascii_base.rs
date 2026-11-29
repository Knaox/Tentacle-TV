//! La BASE ASCII d'une lettre accentuée — ce que
//! `title.normalize("NFD").replace(/[^A-Za-z0-9]/g, "")` garde d'un caractère :
//! la première lettre (ou le premier chiffre) ASCII de sa décomposition.

use crate::library::search::nfd::push_nfd;

/// La lettre ou le chiffre ASCII que porte `c` une fois décomposé ; `None` :
/// il n'en porte pas (signe, espace, lettre d'un autre alphabet).
pub fn ascii_base(c: char) -> Option<char> {
    if c.is_ascii() {
        return c.is_ascii_alphanumeric().then_some(c);
    }
    let mut decomposed = String::new();
    push_nfd(c, &mut decomposed);
    decomposed.chars().find(char::is_ascii_alphanumeric)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_accented_letter_gives_its_ascii_base() {
        assert_eq!(ascii_base('É'), Some('E'));
        assert_eq!(ascii_base('ç'), Some('c'));
        assert_eq!(ascii_base('Å'), Some('A'));
        assert_eq!(ascii_base('7'), Some('7'));
        assert_eq!(ascii_base('ø'), None);
        assert_eq!(ascii_base('日'), None);
        assert_eq!(ascii_base('!'), None);
    }
}
