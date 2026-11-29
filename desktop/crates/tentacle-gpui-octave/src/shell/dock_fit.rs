//! Le dock à l'étroit — les requêtes de conteneur de `shell.css` (`.octave-dock-aside`,
//! `.octave-dock-zone`) : selon la place, le volume rétrécit ou part, la qualité passe du mot au
//! pictogramme, puis le cœur, le menu, l'arrêt cèdent la place, puis le texte et le volume.
//! Pochette, transport et file ne partent jamais. Règle pure, testée.

/// Ce que le dock montre pour une zone de `zone` points de large.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DockFit {
    /// Largeur fixe de la colonne de droite (`84px`, `36px`), sinon trois colonnes égales.
    pub aside_fixed: Option<f32>,
    /// La glissière du volume (sa largeur), ou rien.
    pub volume: Option<f32>,
    /// La méta (qualité, « sur cet appareil »).
    pub meta: bool,
    /// La qualité en mot (sinon en pictogramme).
    pub quality_label: bool,
    /// Le cœur et le menu du titre en cours.
    pub now_actions: bool,
    /// L'arrêt (et la transition douce).
    pub extra: bool,
    /// La valeur de la transition douce s'écrit dans sa pastille (« 5 s »).
    pub crossfade_label: bool,
    /// Le titre et ses artistes.
    pub now_text: bool,
}

/// `zone` : la largeur de la colonne du centre (la page), où le dock flotte.
pub fn dock_fit(zone: f32) -> DockFit {
    // `px-[--oc-dock-inset]` (16 de part et d'autre), `max-w-[--oc-dock-max]`, `px-3`, `gap-4`.
    let dock = (zone - 32.0).min(1320.0);
    let narrow = zone <= 780.0;
    let tight = zone <= 600.0;
    let aside_fixed = if tight {
        Some(36.0)
    } else if narrow {
        Some(84.0)
    } else {
        None
    };
    let aside = aside_fixed.unwrap_or((dock - 24.0 - 32.0) / 3.0);
    let volume = match aside {
        w if w < 240.0 => None,
        w if w < 300.0 => Some(64.0),
        w if w < 356.0 => Some(96.0),
        w if w < 380.0 => Some(72.0),
        w if w < 416.0 => Some(96.0),
        w if w < 440.0 => Some(72.0),
        _ => Some(96.0),
    };
    DockFit {
        aside_fixed,
        volume: if tight { None } else { volume },
        meta: !narrow && aside >= 270.0,
        quality_label: aside >= 356.0,
        now_actions: !narrow,
        extra: !narrow,
        crossfade_label: !narrow && aside >= 416.0,
        now_text: !tight,
    }
}

#[cfg(test)]
mod tests {
    use super::dock_fit;

    #[test]
    fn a_1440_points_file_fermee_le_volume_fait_72_et_la_qualite_se_dit_en_mot() {
        // La colonne du centre : 1440 − 244 (le rail).
        let fit = dock_fit(1196.0);
        assert_eq!(fit.volume, Some(72.0));
        assert!(fit.meta && fit.quality_label && fit.now_actions);
    }

    #[test]
    fn a_l_etroit_le_cœur_et_l_arret_cedent_puis_le_texte() {
        let narrow = dock_fit(760.0);
        assert!(!narrow.now_actions && !narrow.extra && narrow.now_text);
        assert_eq!(narrow.aside_fixed, Some(84.0));
        let tight = dock_fit(560.0);
        assert!(!tight.now_text && tight.volume.is_none());
    }
}
