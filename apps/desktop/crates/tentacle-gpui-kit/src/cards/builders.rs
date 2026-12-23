//! Les réglages de construction d'une carte (`TitleCard::new(…).in_rail().caption(…)`).
use super::card::{CardCaption, TitleCard};

impl TitleCard {
    /// La carte est dans une rangée (qui lui fera de la place pour sa mini-carte).
    pub fn in_rail(mut self) -> Self {
        self.in_rail = true;
        self
    }

    /// Une carte de recommandation (« Pour vous », rangées reco) : le plateau de la variante `reco`
    /// — « Lire » discret, pas de hors ligne, « Ne plus me proposer » (→ `CardDismissed`).
    pub fn variant_reco(mut self) -> Self {
        self.reco = true;
        self
    }

    /// Une vignette dont le clic ouvre la fiche (Ma liste, Mes favoris) : son plateau est celui d'une affiche.
    pub fn detail_click(mut self) -> Self {
        self.detail_click = true;
        self
    }

    pub fn caption(mut self, caption: CardCaption) -> Self {
        self.caption = caption;
        self
    }
}
