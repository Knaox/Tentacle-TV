//! Les survols possibles d'une carte, demandés UNE fois au moteur : par surface (affiche, vignette,
//! mini-carte d'aperçu, recommandation), `[reprise][notable]` — la variante, la reprise, la note et
//! la surface en décident, pas le titre.
use tentacle_client::{CardOverlay, CardOverlayInput, CardOverlaySurface, CardOverlayVariant};

/// Les seize survols : `[reprise][notable]` par surface.
#[derive(Clone)]
pub(super) struct OverlaySet {
    pub(super) poster: [[CardOverlay; 2]; 2],
    pub(super) landscape: [[CardOverlay; 2]; 2],
    pub(super) preview: [[CardOverlay; 2]; 2],
    pub(super) reco: [[CardOverlay; 2]; 2],
}

fn overlay_input(
    variant: CardOverlayVariant,
    resume: bool,
    rateable: bool,
    preview: bool,
    offline: bool,
) -> CardOverlayInput {
    CardOverlayInput {
        variant,
        in_library: true,
        playable: true,
        resume: Some(resume),
        rateable,
        // Le bureau sait garder hors ligne (`supportsDownloads()` du web) ; une séance de PROFIL
        // n'en voit rien (`offlineSurfaceOf`, D-34) : le hors ligne est au compte de l'appareil.
        offline: Some(offline),
        request: None,
        local: None,
        surface: preview.then_some(CardOverlaySurface::Preview),
    }
}

/// Les seize survols demandés : par surface (affiche, vignette, mini-carte, recommandation),
/// `[reprise][notable]`.
pub(super) fn overlay_inputs(offline: bool) -> Vec<CardOverlayInput> {
    let mut inputs = Vec::with_capacity(16);
    for (variant, preview) in [
        (CardOverlayVariant::Poster, false),
        (CardOverlayVariant::Landscape, false),
        (CardOverlayVariant::Poster, true),
        (CardOverlayVariant::Reco, false),
    ] {
        for resume in [false, true] {
            for rateable in [false, true] {
                inputs.push(overlay_input(variant, resume, rateable, preview, offline));
            }
        }
    }
    inputs
}

/// Les seize réponses, dans l'ordre des demandes : par surface, `[reprise][notable]`.
pub(super) fn overlay_set(found: [CardOverlay; 16]) -> OverlaySet {
    let [
        p00,
        p01,
        p10,
        p11,
        l00,
        l01,
        l10,
        l11,
        v00,
        v01,
        v10,
        v11,
        r00,
        r01,
        r10,
        r11,
    ] = found;
    OverlaySet {
        poster: [[p00, p01], [p10, p11]],
        landscape: [[l00, l01], [l10, l11]],
        preview: [[v00, v01], [v10, v11]],
        reco: [[r00, r01], [r10, r11]],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_recommandations_ont_leurs_quatre_survols_en_dernier() {
        let inputs = overlay_inputs(true);
        assert_eq!(inputs.len(), 16);
        assert!(
            inputs[..12]
                .iter()
                .all(|input| input.variant != CardOverlayVariant::Reco)
        );
        assert!(
            inputs[12..]
                .iter()
                .all(|input| input.variant == CardOverlayVariant::Reco)
        );
        // `[reprise][notable]` : la reprise d'abord, puis la note.
        let order: Vec<(Option<bool>, bool)> = inputs[12..]
            .iter()
            .map(|input| (input.resume, input.rateable))
            .collect();
        assert_eq!(
            order,
            [
                (Some(false), false),
                (Some(false), true),
                (Some(true), false),
                (Some(true), true)
            ]
        );
    }
}
