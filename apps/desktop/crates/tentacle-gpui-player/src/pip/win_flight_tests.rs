use super::*;

fn b(x: f64, y: f64, width: f64, height: f64) -> Box2 {
    Box2 { x, y, width, height }
}

fn close(a: &Box2, e: &Box2) -> bool {
    (a.x - e.x).abs() < 1e-6
        && (a.y - e.y).abs() < 1e-6
        && (a.width - e.width).abs() < 1e-6
        && (a.height - e.height).abs() < 1e-6
}

#[test]
fn the_polynomial_is_the_ease_out_curve() {
    // 280 ms, de 1 920 à 480 : à chaque instant, le polynôme vaut l'interpolation de la courbe.
    let (a, z, ms) = (1920.0, 480.0, 280.0);
    let c = cubic(a, z, ms);
    for step in 0..=28 {
        let tau = f64::from(step) * 0.01;
        let want = a + (z - a) * ease_out_cubic(tau * 1000.0 / ms);
        assert!((eval(&c, tau) - want).abs() < 1e-6, "τ = {tau}");
    }
    // Ses deux bouts : départ exact, arrivée exacte et pente nulle (l'image se pose).
    assert_eq!(eval(&c, 0.0), a);
    assert!((eval(&c, 0.28) - z).abs() < 1e-9);
    let slope = c[1] + 2.0 * c[2] * 0.28 + 3.0 * c[3] * 0.28 * 0.28;
    assert!(slope.abs() < 1e-6);
    // Une durée nulle : l'arrivée tout de suite.
    assert_eq!(cubic(a, z, 0.0), [z, 0.0, 0.0, 0.0]);
}

#[test]
fn the_picture_leaves_from_its_place_and_lands_on_the_target() {
    // Le lecteur : un tampon de 1 280 × 720 à (100, 50), un film 2,39:1 (bandes en haut et en bas).
    let picture = picture_of((1280, 720), 2.39);
    assert!(picture.y > 0.0 && (picture.width - 1280.0).abs() < 1e-9);
    let from = b(100.0, 50.0 + picture.y, picture.width, picture.height);
    // Le coin du PiP : 480 de large, au ratio de l'image.
    let to = b(1300.0, 700.0, 480.0, 480.0 / 2.39);
    let plan = FlightPlan::new(&picture, &from, &to, 280.0);
    let (x, y, w, h) = plan.stage;
    let stage = b(f64::from(x), f64::from(y), f64::from(w), f64::from(h));
    // La fenêtre d'envol couvre les deux places.
    assert!(stage.x <= from.x && stage.y <= from.y && stage.x <= to.x && stage.y <= to.y);
    assert!(stage.x + stage.width >= to.x + to.width && stage.y + stage.height >= from.y + from.height);
    // Au départ l'image est là où le lecteur la montrait, à l'arrivée sur sa place (repère de la
    // fenêtre d'envol) ; seule l'image vole, ses bandes restent hors du clip.
    let local = |r: &Box2| b(r.x - stage.x, r.y - stage.y, r.width, r.height);
    assert!(close(&plan.at(0.0).apply(&plan.clip), &local(&from)));
    assert!(close(&plan.at(1.0).apply(&plan.clip), &local(&to)));
    assert_eq!(plan.clip, picture);
    // En chemin : le ratio de l'image tient (jamais écrasée ni étirée).
    for step in 1..10 {
        let shown = plan.at(f64::from(step) / 10.0).apply(&plan.clip);
        assert!((shown.width / shown.height - 2.39).abs() < 1e-6);
    }
}

#[test]
fn a_return_flies_the_whole_buffer_back_to_the_player() {
    // Le PiP : un tampon sans bandes ; il regagne l'image du lecteur, plus grande, ailleurs.
    let picture = picture_of((480, 270), 16.0 / 9.0);
    assert_eq!(picture, b(0.0, 0.0, 480.0, 270.0));
    let (from, to) = (b(1400.0, 780.0, 480.0, 270.0), b(0.0, 0.0, 1920.0, 1080.0));
    let plan = FlightPlan::new(&picture, &from, &to, 220.0);
    assert_eq!(plan.stage, (0, 0, 1920, 1080));
    assert_eq!(
        plan.from,
        Affine {
            sx: 1.0,
            sy: 1.0,
            dx: 1400.0,
            dy: 780.0
        }
    );
    assert_eq!(
        plan.to,
        Affine {
            sx: 4.0,
            sy: 4.0,
            dx: 0.0,
            dy: 0.0
        }
    );
}

#[test]
fn fit_and_identity() {
    let picture = b(0.0, 0.0, 640.0, 360.0);
    assert_eq!(fit(&picture, &picture, (0.0, 0.0)), Affine::IDENTITY);
    // Un tampon vide ne se divise pas : échelle 1.
    assert_eq!(fit(&b(0.0, 0.0, 0.0, 0.0), &picture, (0.0, 0.0)).sx, 1.0);
    // Des pixels fractionnaires : la fenêtre d'envol les englobe.
    let plan = FlightPlan::new(
        &picture,
        &b(10.4, 20.6, 640.0, 360.0),
        &b(10.4, 20.6, 640.0, 360.0),
        120.0,
    );
    assert_eq!(plan.stage, (10, 20, 641, 361));
}
