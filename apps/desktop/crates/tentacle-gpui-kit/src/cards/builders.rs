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

    /// L'écart entre deux colonnes de sa grille (`ROW_GAP` d'office) : sa bande-annonce couvre des colonnes entières.
    pub fn grid_gap(mut self, gap: f32) -> Self {
        self.grid_gap = gap;
        self
    }

    /// Une barre accrochée au-dessus de sa grille : son bas, relevé par la page (points de la fenêtre).
    pub fn under(mut self, bar: Option<std::rc::Rc<std::cell::Cell<Option<f32>>>>) -> Self {
        self.ceiling = bar;
        self
    }

    /// Qui prévenir quand on la vise. La carte le dit elle-même : ouverte, elle est plus large que sa case.
    pub fn watch(&mut self, watcher: super::card::Watcher) {
        self.watcher = Some(watcher);
    }

    /// « 94 % » en haut à gauche de son image (`matched`).
    pub fn set_match(&mut self, percent: Option<f64>, cx: &mut gpui::Context<Self>) {
        if self.matched != percent {
            self.matched = percent;
            cx.notify();
        }
    }

    pub fn caption(mut self, caption: CardCaption) -> Self {
        self.caption = caption;
        self
    }
}
