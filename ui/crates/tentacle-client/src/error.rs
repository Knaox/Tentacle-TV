//! Le refus d'une intention, vu de l'interface.

use std::fmt;

/// Un refus du moteur : un code d'une liste fermée, jamais un message brut
/// (`not_started`, `no_session`, `no_server`, `offline`…). L'écran le traduit
/// par sa clé i18n ; il ne l'affiche jamais tel quel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refused {
    pub code: String,
}

impl Refused {
    pub fn new(code: impl Into<String>) -> Self {
        Self { code: code.into() }
    }

    /// La réponse reçue n'est pas celle du domaine demandé : un défaut du
    /// transport, jamais vu — traité comme un refus interne.
    pub fn internal() -> Self {
        Self::new("internal")
    }
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "refused: {}", self.code)
    }
}

impl std::error::Error for Refused {}
