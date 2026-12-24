//! L'APPROCHE d'une boîte d'image — `useNearViewport("400px")` de `CardImage.tsx` : un
//! `IntersectionObserver` dont la RACINE est la fenêtre (le document défile), agrandie de 400 px.
//! La marge n'agrandit que la racine : une rangée qui défile horizontalement coupe ses cartes SANS
//! marge — une affiche hors de la fenêtre en largeur n'est pas demandée tant qu'on ne fait pas
//! défiler la rangée ; la rangée suivante, sous le pli, l'est à 400 px.
//!
//! ⚠️ Le masque de découpe de GPUI ne dit PAS la distance d'une boîte cachée : une découpe qui la
//! cache entièrement réduit le masque à un rectangle VIDE collé à son bord (`Bounds::intersect`
//! borne le coin bas droit au coin haut gauche). Agrandir la boîte et la croiser avec ce rectangle
//! répondait donc VRAI pour toute boîte à droite d'une rangée ou sous la page, à n'importe quelle
//! distance : l'accueil demandait TOUTES ses images (86 au banc, ~10 chez CEF, D-32). Le masque ne
//! sert plus qu'à dire « à l'écran » (croisement strict, juste même vide) ; la distance se mesure
//! à la fenêtre.
use gpui::{Bounds, Pixels, Size, point, px};

/// Marge d'approche (`useNearViewport("400px")`), en hauteur seulement.
pub(super) const NEAR_MARGIN: Pixels = px(400.0);
/// Marge de relâche — plus large que l'approche, et dans les deux axes : une rangée qu'on fait
/// aller et venir ne relâche pas ce qu'elle vient de montrer. 800 (1 200 avant I-7) : au-delà, une
/// image ne sert plus — elle quitte la mémoire et revient du DISQUE si on y revient (`spill.rs`).
pub(super) const RELEASE_MARGIN: Pixels = px(800.0);

/// La boîte est-elle (même en partie) À L'ÉCRAN — dans toutes les découpes de ses parents ?
/// `mask` : le masque de découpe courant (vide quand une découpe la cache : faux).
pub(super) fn shown(bounds: Bounds<Pixels>, mask: Bounds<Pixels>) -> bool {
    bounds.size.width > px(0.0) && bounds.size.height > px(0.0) && bounds.intersects(&mask)
}

/// La boîte est-elle à l'approche ? `near` : elle l'était (on mesure alors la relâche).
pub(super) fn approaching(bounds: Bounds<Pixels>, mask: Bounds<Pixels>, window: Size<Pixels>, near: bool) -> bool {
    if shown(bounds, mask) {
        return true;
    }
    let (across, along) = if near {
        (RELEASE_MARGIN, RELEASE_MARGIN)
    } else {
        (px(0.0), NEAR_MARGIN)
    };
    let root = Bounds::from_corners(
        point(-across, -along),
        point(window.width + across, window.height + along),
    );
    bounds.intersects(&root)
}

/// Dans une vue portée (`crate::carry`), la boîte se remet en place avant d'approcher, ou de s'éloigner assez pour
/// relâcher son image. `near` : ce qu'`approaching` vient de dire.
pub(super) fn bound_carry(bounds: Bounds<Pixels>, near: bool, window: &mut gpui::Window) {
    let view = window.viewport_size();
    let (across, along) = if near {
        (RELEASE_MARGIN, RELEASE_MARGIN)
    } else {
        (px(0.0), NEAR_MARGIN)
    };
    let root = Bounds::from_corners(point(-across, -along), point(view.width + across, view.height + along));
    crate::carry::bound(bounds, root, window);
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::size;

    const WINDOW: Size<Pixels> = Size {
        width: px(1440.0),
        height: px(900.0),
    };

    fn card(x: f32, y: f32) -> Bounds<Pixels> {
        Bounds::new(point(px(x), px(y)), size(px(200.0), px(300.0)))
    }

    /// Le masque que GPUI pose sur la boîte : sa propre découpe croisée avec celle de ses parents.
    fn mask(card: Bounds<Pixels>, clip: Bounds<Pixels>) -> Bounds<Pixels> {
        card.intersect(&clip)
    }

    /// La découpe d'une rangée (en largeur seulement) dans la page (la fenêtre, sous la barre).
    fn row_clip() -> Bounds<Pixels> {
        Bounds::from_corners(point(px(72.0), px(64.0)), point(px(1440.0), px(900.0)))
    }

    #[test]
    fn une_affiche_a_droite_de_sa_rangee_n_approche_pas_a_n_importe_quelle_distance() {
        for x in [1500.0, 1800.0, 3000.0, 9000.0] {
            let poster = card(x, 400.0);
            assert!(!approaching(poster, mask(poster, row_clip()), WINDOW, false), "x = {x}");
        }
    }

    #[test]
    fn une_affiche_a_l_ecran_ou_a_moins_de_400_px_sous_le_pli_approche() {
        let visible = card(300.0, 500.0);
        assert!(approaching(visible, mask(visible, row_clip()), WINDOW, false));
        let below = card(300.0, 1250.0);
        assert!(
            approaching(below, mask(below, row_clip()), WINDOW, false),
            "350 px sous le pli"
        );
        let far = card(300.0, 1400.0);
        assert!(
            !approaching(far, mask(far, row_clip()), WINDOW, false),
            "500 px sous le pli"
        );
        let above = card(300.0, -650.0);
        assert!(
            approaching(above, mask(above, row_clip()), WINDOW, false),
            "350 px au-dessus"
        );
    }

    #[test]
    fn la_relache_ne_vient_qu_a_800_px_dans_les_deux_axes() {
        let right = card(2100.0, 400.0);
        assert!(
            approaching(right, mask(right, row_clip()), WINDOW, true),
            "660 px à droite : gardée"
        );
        let gone = card(2300.0, 400.0);
        assert!(
            !approaching(gone, mask(gone, row_clip()), WINDOW, true),
            "860 px : relâchée"
        );
        let below = card(300.0, 1600.0);
        assert!(approaching(below, mask(below, row_clip()), WINDOW, true));
        let deep = card(300.0, 1800.0);
        assert!(!approaching(deep, mask(deep, row_clip()), WINDOW, true));
    }

    #[test]
    fn a_l_ecran_se_lit_au_masque_meme_vide() {
        let inside = card(300.0, 500.0);
        assert!(shown(inside, mask(inside, row_clip())));
        // Cachée par la rangée (à droite) ou par la page (dessous, dessus) : masque vide, pas à l'écran.
        for hidden in [
            card(1600.0, 500.0),
            card(300.0, 1000.0),
            card(300.0, -400.0),
            card(-300.0, 500.0),
        ] {
            assert!(!shown(hidden, mask(hidden, row_clip())), "{hidden:?}");
        }
        // À moitié dans la rangée : à l'écran.
        let half = card(1340.0, 500.0);
        assert!(shown(half, mask(half, row_clip())));
    }
}
