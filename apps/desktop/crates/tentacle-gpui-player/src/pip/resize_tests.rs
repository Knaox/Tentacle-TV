use super::*;
use crate::pip::rules::{MAX_SHARE_FLOATING, width_limits};

const SCREEN: Box2 = Box2 {
    x: 0.0,
    y: 0.0,
    width: 2560.0,
    height: 1440.0,
};
const WIDE: f64 = 16.0 / 9.0;

fn limits() -> WidthLimits {
    width_limits(WIDE, &SCREEN, MAX_SHARE_FLOATING)
}

#[test]
fn a_window_pinned_bottom_right_offers_its_top_and_left_edges() {
    let grips = Grips::facing(true, true);
    assert_eq!(
        grips,
        Grips {
            left: true,
            right: false,
            top: true,
            bottom: false
        }
    );
    assert_eq!(grips.corner(), Some(Grip::TopLeft));
    assert_eq!(Grips::facing(false, false).corner(), Some(Grip::BottomRight));
    assert_eq!(Grips::facing(true, false).corner(), Some(Grip::BottomLeft));
    assert!(!Grips::default().any());
    assert_eq!(Grips::default().corner(), None);
}

#[test]
fn the_band_finds_the_edge_and_the_corner() {
    let (grips, window) = (Grips::facing(true, true), (516.0, 306.0));
    let at = |x, y| grips.at((x, y), window, 24.0, 46.0);
    assert_eq!(at(5.0, 150.0), Some(Grip::Left));
    assert_eq!(at(250.0, 10.0), Some(Grip::Top));
    // Le coin : sur une bande, à portée de l'autre bord libre.
    assert_eq!(at(5.0, 5.0), Some(Grip::TopLeft));
    assert_eq!(at(40.0, 10.0), Some(Grip::TopLeft));
    assert_eq!(at(10.0, 40.0), Some(Grip::TopLeft));
    // Dans l'image, au-delà de la bande : rien (les boutons y sont).
    assert_eq!(at(30.0, 30.0), None);
    assert_eq!(at(258.0, 153.0), None);
    // Les bords TENUS par le compositeur ne se saisissent pas.
    assert_eq!(at(510.0, 150.0), None);
    assert_eq!(at(250.0, 300.0), None);
    // Près d'un coin tenu, le bord libre reste un bord.
    assert_eq!(at(5.0, 300.0), Some(Grip::Left));
    assert_eq!(at(510.0, 5.0), Some(Grip::Top));
    // Hors de la fenêtre : rien.
    assert_eq!(at(-1.0, 10.0), None);
    let all = Grips {
        left: true,
        right: true,
        top: true,
        bottom: true,
    };
    assert_eq!(all.at((510.0, 300.0), window, 24.0, 46.0), Some(Grip::BottomRight));
    assert_eq!(all.at((510.0, 150.0), window, 24.0, 46.0), Some(Grip::Right));
}

#[test]
fn the_pulled_edge_leads_and_the_ratio_follows() {
    assert_eq!(pulled_size(Lead::Width, (800.0, 10.0), WIDE, limits()), (800.0, 450.0));
    assert_eq!(pulled_size(Lead::Height, (10.0, 450.0), WIDE, limits()), (800.0, 450.0));
    // Un coin : la plus grande des deux demandes, sans saut.
    assert_eq!(
        pulled_size(Lead::Larger, (800.0, 300.0), WIDE, limits()),
        (800.0, 450.0)
    );
    assert_eq!(
        pulled_size(Lead::Larger, (500.0, 450.0), WIDE, limits()),
        (800.0, 450.0)
    );
    // Les bornes : jamais sous 256 × 144, jamais plus de 60 % de l'écran.
    assert_eq!(pulled_size(Lead::Width, (40.0, 0.0), WIDE, limits()), (256.0, 144.0));
    assert_eq!(
        pulled_size(Lead::Larger, (-500.0, -500.0), WIDE, limits()),
        (256.0, 144.0)
    );
    assert_eq!(pulled_size(Lead::Width, (9000.0, 0.0), WIDE, limits()), (1536.0, 864.0));
    assert_eq!(
        pulled_size(Lead::Width, (f64::NAN, 0.0), WIDE, limits()),
        (256.0, 144.0)
    );
    // Un ratio illisible vaut 16:9.
    assert_eq!(
        pulled_size(Lead::Width, (800.0, 0.0), f64::NAN, limits()),
        (800.0, 450.0)
    );
}

#[test]
fn the_opposite_edge_never_moves_in_a_system_pull() {
    let proposed = Box2 {
        x: 100.0,
        y: 100.0,
        width: 800.0,
        height: 300.0,
    };
    // Le coin haut-gauche tiré : le coin bas-droit reste.
    let b = pulled_box(Grip::TopLeft, &proposed, WIDE, limits());
    assert_eq!((b.width, b.height), (800.0, 450.0));
    assert_eq!((b.x + b.width, b.y + b.height), (900.0, 400.0));
    // Le bord droit : la gauche et le haut restent, le bas suit le ratio.
    let b = pulled_box(Grip::Right, &proposed, WIDE, limits());
    assert_eq!((b.x, b.y, b.width, b.height), (100.0, 100.0, 800.0, 450.0));
    // Le bas : la hauteur mène, la gauche reste.
    let b = pulled_box(Grip::Bottom, &proposed, WIDE, limits());
    assert_eq!((b.x, b.y, b.width, b.height), (100.0, 100.0, 533.0, 300.0));
    // Sous le minimum : le cadre s'arrête, le bord d'en face ne recule pas.
    let small = Box2 {
        x: 500.0,
        y: 500.0,
        width: 50.0,
        height: 20.0,
    };
    let b = pulled_box(Grip::Left, &small, WIDE, limits());
    assert_eq!((b.x + b.width, b.width, b.height), (550.0, 256.0, 144.0));
}

#[test]
fn a_still_hand_asks_for_nothing_whatever_the_window_became() {
    // Fenêtre tenue en bas à droite, coin haut-gauche saisi à (6, 9).
    let pull = Pull::start(Grip::TopLeft, (6.0, 9.0), (516.0, 306.0));
    assert_eq!(pull.proposed((6.0, 9.0), (516.0, 306.0)), (516.0, 306.0));
    // La main part de 100 vers la gauche et de 40 vers le haut (hors de la fenêtre).
    assert_eq!(pull.proposed((-94.0, -31.0), (516.0, 306.0)), (616.0, 346.0));
    // La fenêtre a grandi sous la main immobile (le compositeur a suivi, en partie puis en
    // entier) : sa position relative a changé, la demande NON.
    assert_eq!(pull.proposed((-34.0, 3.0), (576.0, 340.0)), (616.0, 346.0));
    assert_eq!(pull.proposed((6.0, 9.0), (616.0, 346.0)), (616.0, 346.0));
}

#[test]
fn an_edge_pull_leaves_the_other_axis_to_the_ratio() {
    let pull = Pull::start(Grip::Left, (10.0, 150.0), (516.0, 306.0));
    assert_eq!(pull.proposed((-40.0, 90.0), (516.0, 306.0)), (566.0, 306.0));
    // Tenue en haut à gauche : le bord droit et le bas mènent par la position seule.
    let pull = Pull::start(Grip::BottomRight, (510.0, 300.0), (516.0, 306.0));
    assert_eq!(pull.proposed((610.0, 340.0), (516.0, 306.0)), (616.0, 346.0));
    assert_eq!(pull.proposed((610.0, 340.0), (600.0, 330.0)), (616.0, 346.0));
}
