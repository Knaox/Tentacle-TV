//! Essais de `linux_window.rs` : le coin visé par un glisser, la fenêtre et son cadre.
use super::*;

const SCREEN: Box2 = Box2 {
    x: 0.0,
    y: 0.0,
    width: 2560.0,
    height: 1440.0,
};

#[test]
fn un_petit_glisser_garde_le_coin_un_grand_en_change() {
    let window = (500.0, 300.0);
    let c = Corner::BottomRight;
    assert_eq!(c.after_drag(-80.0, -40.0, window, &SCREEN), Corner::BottomRight);
    assert_eq!(c.after_drag(-1500.0, 0.0, window, &SCREEN), Corner::BottomLeft);
    assert_eq!(c.after_drag(0.0, -900.0, window, &SCREEN), Corner::TopRight);
    assert_eq!(c.after_drag(-1500.0, -900.0, window, &SCREEN), Corner::TopLeft);
    assert_eq!(
        Corner::TopLeft.after_drag(1500.0, 900.0, window, &SCREEN),
        Corner::BottomRight
    );
}

#[test]
fn la_fenetre_est_la_video_et_son_cadre() {
    let (w, h) = window_size((640.0, 360.0), 16.0 / 9.0, &SCREEN);
    let inset = PipFrame::of_platform().inset();
    assert_eq!((w - 2.0 * inset, h - 2.0 * inset), (640.0, 360.0));
}
