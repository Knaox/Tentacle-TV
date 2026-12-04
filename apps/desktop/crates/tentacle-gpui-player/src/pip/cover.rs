//! Le CACHE du PiP dans la fenêtre de l'application (L-2, retour de Damien du 04/12 : « si je mets
//! ma souris sur le PiP, elle focus parfois les éléments qui sont derrière »). Le PiP est une AUTRE
//! fenêtre, posée au-dessus de celle de l'application : sous lui, la page ne doit rien sentir du
//! pointeur — ni survol, ni curseur, ni clic, ni molette. Deux gestes, et cette règle :
//!
//! - macOS : la fenêtre de l'application, ACTIVE (le PiP ne l'est jamais), peut recevoir les
//!   mouvements du pointeur au-dessus du PiP (sa zone de suivi est « toujours active ») ; un calque de
//!   racine OPAQUE au pointeur (`occlude`) se pose dans la page, exactement à la place du PiP
//!   (`stage/pip/cover.rs`) — rien de ce qui est dessous n'y est plus touché ;
//! - partout : quand le pointeur ENTRE dans le PiP, la page apprend qu'il n'est plus chez elle
//!   (`video/pip_cover.rs`) — GPUI garde sinon la dernière place vue, au bord du PiP, et l'élément
//!   qui s'y trouvait restait « survolé » (son aperçu partait, son curseur restait).

use super::rules::Box2;

/// Le cadre `pip` vu du contenu `content` de la fenêtre de l'application — les deux dans le repère
/// des règles (haut à gauche de l'écran principal, en points) : origine en haut à gauche de ce
/// contenu, borné à lui. `None` : rien en commun (le PiP détaché ailleurs à l'écran).
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub(crate) fn cover_in_page(pip: &Box2, content: &Box2) -> Option<Box2> {
    let left = pip.x.max(content.x);
    let top = pip.y.max(content.y);
    let right = (pip.x + pip.width).min(content.x + content.width);
    let bottom = (pip.y + pip.height).min(content.y + content.height);
    (right > left && bottom > top).then_some(Box2 {
        x: left - content.x,
        y: top - content.y,
        width: right - left,
        height: bottom - top,
    })
}

#[cfg(test)]
mod tests {
    use super::{Box2, cover_in_page};

    fn b(x: f64, y: f64, width: f64, height: f64) -> Box2 {
        Box2 { x, y, width, height }
    }

    /// La fenêtre de l'application : 1200 × 800 points, posée à (100, 50) sur l'écran.
    const CONTENT: Box2 = Box2 {
        x: 100.0,
        y: 50.0,
        width: 1200.0,
        height: 800.0,
    };

    #[test]
    fn a_docked_pip_is_covered_where_it_sits_in_the_page() {
        // Ancré en bas à droite de la page : le cache est sa place, dans le repère de la page.
        let pip = b(950.0, 600.0, 330.0, 190.0);
        assert_eq!(cover_in_page(&pip, &CONTENT), Some(b(850.0, 550.0, 330.0, 190.0)));
    }

    #[test]
    fn a_detached_pip_astride_the_window_is_covered_only_inside_it() {
        // Détaché, à cheval sur le bord droit : la part hors de la fenêtre n'est pas à la page.
        let pip = b(1200.0, 100.0, 400.0, 225.0);
        assert_eq!(cover_in_page(&pip, &CONTENT), Some(b(1100.0, 50.0, 100.0, 225.0)));
        // À cheval sur le haut (au-dessus du bandeau) : bornée au contenu.
        let pip = b(300.0, 0.0, 400.0, 225.0);
        assert_eq!(cover_in_page(&pip, &CONTENT), Some(b(200.0, 0.0, 400.0, 175.0)));
    }

    #[test]
    fn a_detached_pip_elsewhere_on_the_screen_covers_nothing() {
        assert_eq!(cover_in_page(&b(1400.0, 100.0, 400.0, 225.0), &CONTENT), None);
        // Bord contre bord : rien en commun.
        assert_eq!(cover_in_page(&b(1300.0, 100.0, 400.0, 225.0), &CONTENT), None);
    }

    #[test]
    fn a_fullscreen_window_takes_the_whole_screen() {
        // L-1 : la fenêtre plein écran à l'origine de l'écran ; le PiP ancré dedans.
        let screen = b(0.0, 0.0, 1512.0, 982.0);
        let pip = b(1150.0, 740.0, 342.0, 222.0);
        assert_eq!(cover_in_page(&pip, &screen), Some(pip));
    }
}
