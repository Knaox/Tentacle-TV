//! CE QUE L'EXTENSION A RENDU d'une recherche, page après page, et les pochettes que ses rangées attendent.

use serde_json::Value;

/// Les pochettes d'une section : l'écran les prépare, dans un budget.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Art {
    #[default]
    Unasked,
    Waiting,
    Ready,
}

/// Ce que l'extension a rendu.
#[derive(Default)]
pub(super) struct Pages {
    /// `None` : on ne sait pas encore si une extension répond.
    pub available: Option<bool>,
    pub pages: Vec<Value>,
    pub complete: bool,
    /// Une page a échoué : plus rien ne viendra.
    pub failed: bool,
    pub art: Art,
    /// Ce qui en est montré ; `None` : rien encore.
    pub shown: Option<Value>,
}

impl Pages {
    pub fn provisional(&self) -> bool {
        self.pages.last().is_some_and(|page| page["provisional"] == true)
    }

    /// Une page montrable, ou plus rien à attendre (`externalReadiness`).
    pub fn ready(&self) -> bool {
        match self.available {
            None => false,
            Some(false) => true,
            Some(true) => self.failed || self.complete || (!self.pages.is_empty() && !self.provisional()),
        }
    }
}

/// Une image à préparer avant de montrer cette section.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct ArtAsk {
    pub section: String,
    pub urls: Vec<String>,
}

/// Demande les pochettes d'une section, une seule fois ; aucune à attendre : elle est prête.
pub(super) fn ask_art(art: &mut Art, section: &str, urls: impl FnOnce() -> Vec<String>, asks: &mut Vec<ArtAsk>) {
    if *art != Art::Unasked {
        return;
    }
    let urls = urls();
    if urls.is_empty() {
        *art = Art::Ready;
        return;
    }
    *art = Art::Waiting;
    asks.push(ArtAsk {
        section: section.to_owned(),
        urls,
    });
}
