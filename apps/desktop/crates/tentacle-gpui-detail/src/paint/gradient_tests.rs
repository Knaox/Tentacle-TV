//! Les essais des dégradés rastérisés (`gradient`) : les règles du CSS, au niveau près.
use super::gradient::*;

const BLACK: [f32; 3] = [0.0, 0.0, 0.0];

fn black(alpha: f32) -> Rgba {
    [BLACK[0], BLACK[1], BLACK[2], alpha]
}

fn grid(columns: u32, rows: u32, cell: f32) -> Grid {
    Grid {
        columns,
        rows,
        cell,
        origin_x: 0.0,
        origin_y: 0.0,
    }
}

#[test]
fn un_texel_hors_de_la_toile_repete_son_bord() {
    // Noir plein sur 10 points ; la grille déborde d'un texel de chaque côté : il vaut le bord.
    let layer = vertical(
        vec![stop(black(1.0), At::Part(0.0)), stop(black(1.0), At::Part(1.0))],
        10.0,
    );
    let wide = Grid {
        columns: 1,
        rows: 4,
        cell: 5.0,
        origin_x: 0.0,
        origin_y: -5.0,
    };
    let pixels = rasterize(&[layer], wide, (10.0, 10.0));
    assert_eq!([pixels[3], pixels[7], pixels[11], pixels[15]], [255, 255, 255, 255]);
}

fn vertical(stops: Vec<Stop>, height: f32) -> Layer {
    Layer {
        shape: Shape::Linear { angle_deg: 180.0 },
        stops,
        x: 0.0,
        y: 0.0,
        width: 10.0,
        height,
    }
}

#[test]
fn arrets_repartis_et_en_points() {
    // `.detail-text-scrim` : 0, 55 px, deux arrêts sans place, 220 px, 100 % − 56 px, 100 % − 28 px, fin.
    let stops = vec![
        stop(black(0.0), At::Points(0.0)),
        stop(black(0.08), At::Points(55.0)),
        stop(black(0.26), At::Auto),
        stop(black(0.44), At::Auto),
        stop(black(0.52), At::Points(220.0)),
        stop(black(0.52), At::FromEnd(56.0)),
        stop(black(0.26), At::FromEnd(28.0)),
        stop(black(0.0), At::Auto),
    ];
    let places: Vec<f32> = resolve(&stops, 1000.0).into_iter().map(|(place, _)| place).collect();
    let expected = [0.0, 0.055, 0.11, 0.165, 0.22, 0.944, 0.972, 1.0];
    for (place, wanted) in places.iter().zip(expected) {
        assert!((place - wanted).abs() < 1e-5, "{place} ≠ {wanted}");
    }
}

#[test]
fn vertical_au_niveau_pres() {
    // Noir de 0 à 0,5 sur 100 points : au milieu, 0,25 → 64.
    let layer = vertical(
        vec![stop(black(0.0), At::Part(0.0)), stop(black(0.5), At::Part(1.0))],
        100.0,
    );
    let pixels = rasterize(&[layer], grid(1, 100, 1.0), (10.0, 100.0));
    assert_eq!(pixels[3], 1, "premier texel : 0,5 % de la ligne");
    assert_eq!(pixels[50 * 4 + 3], 64);
    assert_eq!(pixels[99 * 4 + 3], 127);
}

#[test]
fn diagonale_du_css() {
    // 72° dans une boîte 200 × 100 : la ligne mesure 200·sin 72° + 100·cos 72° ≈ 221,1 ;
    // le centre de la boîte est à mi-ligne, le coin bas gauche avant le début.
    let layer = Layer {
        shape: Shape::Linear { angle_deg: 72.0 },
        stops: vec![stop(black(1.0), At::Part(0.0)), stop(black(0.0), At::Part(1.0))],
        x: 0.0,
        y: 0.0,
        width: 200.0,
        height: 100.0,
    };
    let resolved = resolve(&layer.stops, layer.line_length());
    let center = layer.color_at(&resolved, 100.0, 50.0);
    assert!((center[3] - 0.5).abs() < 1e-4);
    let corner = layer.color_at(&resolved, 0.0, 100.0);
    assert!((corner[3] - 1.0).abs() < 1e-4);
}

#[test]
fn composition_source_over() {
    // Deux noirs à 0,5 : 0,75 de noir.
    let half = || {
        vertical(
            vec![stop(black(0.5), At::Part(0.0)), stop(black(0.5), At::Part(1.0))],
            10.0,
        )
    };
    let pixels = rasterize(&[half(), half()], grid(1, 1, 10.0), (10.0, 10.0));
    assert_eq!(pixels[3], 191);
}

#[test]
fn hors_de_sa_boite_un_calque_ne_peint_rien() {
    let mut layer = vertical(
        vec![stop(black(1.0), At::Part(0.0)), stop(black(1.0), At::Part(1.0))],
        10.0,
    );
    layer.y = 50.0;
    layer.width = 100.0;
    let pixels = rasterize(&[layer], grid(1, 2, 40.0), (100.0, 100.0));
    assert_eq!(pixels[3], 0, "au-dessus de la boîte");
    assert_eq!(pixels[7], 255, "dedans");
}
