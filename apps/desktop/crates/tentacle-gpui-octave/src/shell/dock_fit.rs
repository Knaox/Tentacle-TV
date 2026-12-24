//! Ce que la barre de lecture montre selon sa largeur. La pochette, le transport, la file et le muet ne partent
//! jamais ; la vague cède la place à un filet au bas de la barre (on y vise toujours un endroit du titre).
//! Règle pure, testée.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DockFit {
    /// La vague et ses heures (sinon le filet).
    pub wave: bool,
    /// La glissière du volume, et sa largeur.
    pub volume: Option<f32>,
    /// La qualité, et d'où vient le titre.
    pub meta: bool,
    /// Le cœur et le menu du titre en cours.
    pub now_actions: bool,
    /// « + » : ajouter à la dernière playlist, d'un geste.
    pub quick_add: bool,
    /// La transition douce et l'arrêt.
    pub extra: bool,
}

/// `width` : la largeur de la barre de lecture.
pub fn dock_fit(width: f32) -> DockFit {
    DockFit {
        wave: width >= 900.0,
        volume: match width {
            w if w >= 1420.0 => Some(96.0),
            w if w >= 1120.0 => Some(64.0),
            _ => None,
        },
        meta: width >= 1320.0,
        now_actions: width >= 640.0,
        quick_add: width >= 1240.0,
        extra: width >= 760.0,
    }
}

#[cfg(test)]
mod tests {
    use super::dock_fit;

    #[test]
    fn a_1440_colonne_ouverte_la_vague_et_le_volume_sont_la() {
        // 1440 moins la colonne (226) et ses deux écarts de 16.
        let fit = dock_fit(1182.0);
        assert!(fit.wave && fit.extra && fit.now_actions);
        assert_eq!(fit.volume, Some(64.0));
    }

    #[test]
    fn a_960_colonne_repliee_la_vague_cede_la_place_au_filet() {
        let fit = dock_fit(960.0 - 74.0 - 32.0);
        assert!(!fit.wave && fit.volume.is_none());
        assert!(fit.now_actions && fit.extra);
    }
}
