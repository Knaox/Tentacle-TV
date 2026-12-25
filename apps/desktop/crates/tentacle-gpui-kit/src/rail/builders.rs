//! Les réglages de construction d'une rangée (`Rail::new(…).subtitle(…).see_all(…)`).
use gpui::SharedString;

use super::Rail;

impl Rail {
    /// Des vignettes dont le clic ouvre la fiche (Ma liste, Mes favoris).
    pub fn detail_click(mut self) -> Self {
        self.detail_click = true;
        self
    }

    /// Une phrase après le titre (13, tertiaire) : « Là où vous vous êtes arrêté » (Ma liste).
    pub fn subtitle(mut self, subtitle: impl Into<SharedString>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn see_all(mut self, path: Option<String>) -> Self {
        self.see_all = path;
        self
    }
}
