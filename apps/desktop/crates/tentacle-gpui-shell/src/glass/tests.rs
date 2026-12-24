//! La découpe du verre natif sur de VRAIES scènes de GPUI (ordres tirés de son arbre des boîtes) :
//! ce qui va dans la page, sous le verre, au-dessus, et ce que le rendu retire.
use gpui::{
    BorderStyle, Bounds, ContentMask, Corners, Edges, Hsla, Quad, ScaledPixels, Scene, black, point, size, white,
};
use gpui_apple::metal_renderer::glass_split::assign::{self, DROP, FREE, KINDS};
use gpui_apple::metal_renderer::glass_split::{self as split, LiveGlass, SentinelKind, sentinel_color};
use tentacle_gpui_kit::glass as kit;

const QUADS: usize = 1;

fn rect(x: f32, y: f32, w: f32, h: f32) -> Bounds<ScaledPixels> {
    Bounds::new(
        point(ScaledPixels(x), ScaledPixels(y)),
        size(ScaledPixels(w), ScaledPixels(h)),
    )
}

fn plain(bounds: Bounds<ScaledPixels>) -> Quad {
    Quad {
        order: 0,
        border_style: BorderStyle::Solid,
        bounds,
        content_mask: ContentMask {
            bounds: rect(0.0, 0.0, 2000.0, 2000.0),
        },
        background: white().into(),
        border_color: Hsla::default(),
        corner_radii: Corners::default(),
        border_widths: Edges::default(),
    }
}

fn mark(kind: SentinelKind, id: u32, bounds: Bounds<ScaledPixels>) -> Quad {
    Quad {
        background: black().into(),
        border_color: sentinel_color(kind, id),
        ..plain(bounds)
    }
}

/// Un verre `id` à `bounds` : son habit, puis son contenu.
fn glass(scene: &mut Scene, id: u32, bounds: Bounds<ScaledPixels>, content: Bounds<ScaledPixels>) {
    scene.insert_primitive(mark(SentinelKind::Start, id, bounds));
    scene.insert_primitive(plain(bounds));
    scene.insert_primitive(mark(SentinelKind::Habit, id, bounds));
    scene.insert_primitive(plain(content));
    scene.insert_primitive(mark(SentinelKind::End, id, bounds));
}

/// La couche de chaque quad, dans l'ordre de dessin de la scène (ici, celui de leur arrivée : chacun recouvre le précédent).
fn layers(scene: &Scene, live_ids: &[u32]) -> (Vec<u8>, Vec<(u32, u8)>) {
    let mut regions = Vec::new();
    split::regions(&scene.quads, &mut regions);
    let mut live: Vec<LiveGlass> = regions
        .iter()
        .filter(|r| live_ids.contains(&r.id))
        .map(|r| LiveGlass { region: *r, level: 0 })
        .collect();
    let mut targets: [Vec<u8>; KINDS] = Default::default();
    assign::assign(scene, &mut live, &mut targets);
    let levels = live.iter().map(|g| (g.region.id, g.level)).collect();
    (targets[QUADS].clone(), levels)
}

#[test]
fn les_constantes_du_kit_sont_celles_du_rendu() {
    assert_eq!(kit::SENTINEL_HUE, split::SENTINEL_HUE);
    assert_eq!(kit::SENTINEL_START, split::SENTINEL_START);
    assert_eq!(kit::SENTINEL_HABIT, split::SENTINEL_HABIT);
    assert_eq!(kit::SENTINEL_END, split::SENTINEL_END);
    assert_eq!(kit::SENTINEL_ID_SCALE, split::SENTINEL_ID_SCALE);
}

#[test]
fn verre_pose_la_page_dessous_le_contenu_dessus_l_habit_retire() {
    let mut scene = Scene::default();
    scene.insert_primitive(plain(rect(0.0, 0.0, 1000.0, 800.0))); // la page
    glass(
        &mut scene,
        7,
        rect(20.0, 10.0, 300.0, 46.0),
        rect(30.0, 15.0, 50.0, 30.0),
    );
    scene.finish();
    let (targets, levels) = layers(&scene, &[7]);
    assert_eq!(targets, vec![0, DROP, DROP, DROP, 1, DROP]);
    assert_eq!(levels, vec![(7, 1)]);
}

#[test]
fn verre_non_retenu_garde_son_habit_dans_la_page() {
    let mut scene = Scene::default();
    scene.insert_primitive(plain(rect(0.0, 0.0, 1000.0, 800.0)));
    glass(
        &mut scene,
        7,
        rect(20.0, 10.0, 300.0, 46.0),
        rect(30.0, 15.0, 50.0, 30.0),
    );
    scene.finish();
    let (targets, levels) = layers(&scene, &[]);
    assert_eq!(targets, vec![0, DROP, 0, DROP, 0, DROP]);
    assert!(levels.is_empty());
}

#[test]
fn le_voile_d_une_modale_passe_au_dessus_du_verre_et_sa_feuille_au_niveau_2() {
    let mut scene = Scene::default();
    scene.insert_primitive(plain(rect(0.0, 0.0, 1000.0, 800.0)));
    glass(
        &mut scene,
        7,
        rect(20.0, 10.0, 300.0, 46.0),
        rect(30.0, 15.0, 50.0, 30.0),
    );
    scene.insert_primitive(plain(rect(0.0, 0.0, 1000.0, 800.0))); // le voile
    glass(
        &mut scene,
        9,
        rect(300.0, 200.0, 400.0, 300.0),
        rect(320.0, 220.0, 100.0, 20.0),
    );
    scene.finish();
    let (targets, levels) = layers(&scene, &[7, 9]);
    // page, verre 7 (5), voile, verre 9 (5)
    assert_eq!(
        targets[6],
        FREE + 1,
        "le voile recouvre la barre : au-dessus de son verre"
    );
    assert_eq!(&targets[7..], &[DROP, DROP, DROP, 2, DROP], "la feuille : le 2e verre");
    assert_eq!(levels, vec![(7, 1), (9, 2)]);
}

/// La colonne et la barre de filtres, côte à côte au même niveau : la seconde qui paraît ne touche pas la couche de la
/// première (la colonne étirée sur toute la fenêtre, 24/12).
#[test]
fn chaque_verre_a_sa_couche() {
    let mut scene = Scene::default();
    scene.insert_primitive(plain(rect(0.0, 0.0, 1000.0, 800.0)));
    glass(
        &mut scene,
        7,
        rect(20.0, 10.0, 200.0, 700.0),
        rect(30.0, 15.0, 50.0, 30.0),
    );
    glass(
        &mut scene,
        9,
        rect(300.0, 10.0, 600.0, 80.0),
        rect(320.0, 20.0, 100.0, 20.0),
    );
    scene.finish();
    let (targets, levels) = layers(&scene, &[7, 9]);
    assert_eq!(levels, vec![(7, 1), (9, 1)]);
    let at = |bounds| {
        let quad = scene.quads.iter().position(|quad| quad.bounds == bounds);
        targets[quad.expect("le contenu")]
    };
    assert_eq!(at(rect(30.0, 15.0, 50.0, 30.0)), 1);
    assert_eq!(at(rect(320.0, 20.0, 100.0, 20.0)), 2);
}

/// Un verre qui paraît (la marque de son habit en pointillés) garde son habit SOUS lui, dans la page.
#[test]
fn un_verre_qui_parait_garde_son_habit_dans_la_page() {
    let mut scene = Scene::default();
    let bounds = rect(20.0, 10.0, 300.0, 46.0);
    scene.insert_primitive(plain(rect(0.0, 0.0, 1000.0, 800.0)));
    scene.insert_primitive(mark(SentinelKind::Start, 7, bounds));
    scene.insert_primitive(plain(bounds));
    scene.insert_primitive(Quad {
        border_style: BorderStyle::Dashed,
        ..mark(SentinelKind::Habit, 7, bounds)
    });
    scene.insert_primitive(plain(rect(30.0, 15.0, 50.0, 30.0)));
    scene.insert_primitive(mark(SentinelKind::End, 7, bounds));
    scene.finish();
    let (targets, _) = layers(&scene, &[7]);
    assert_eq!(targets, vec![0, DROP, 0, DROP, 1, DROP]);
}

#[test]
fn ce_qui_est_peint_apres_sans_recouvrir_le_verre_reste_dans_la_page() {
    let mut scene = Scene::default();
    scene.insert_primitive(plain(rect(0.0, 0.0, 1000.0, 800.0)));
    glass(
        &mut scene,
        7,
        rect(20.0, 10.0, 300.0, 46.0),
        rect(30.0, 15.0, 50.0, 30.0),
    );
    let apart = rect(500.0, 500.0, 100.0, 100.0);
    scene.insert_primitive(plain(apart));
    scene.finish();
    let (targets, _) = layers(&scene, &[7]);
    let at = scene
        .quads
        .iter()
        .position(|quad| quad.bounds == apart)
        .expect("le quad à part");
    assert_eq!(targets[at], 0);
}

#[test]
fn une_sentinelle_manquante_ou_repetee_ne_declare_aucun_verre() {
    let mut scene = Scene::default();
    scene.insert_primitive(mark(SentinelKind::Start, 3, rect(0.0, 0.0, 10.0, 10.0)));
    scene.insert_primitive(mark(SentinelKind::End, 3, rect(0.0, 0.0, 10.0, 10.0)));
    glass(&mut scene, 4, rect(20.0, 0.0, 10.0, 10.0), rect(21.0, 1.0, 2.0, 2.0));
    glass(&mut scene, 4, rect(40.0, 0.0, 10.0, 10.0), rect(41.0, 1.0, 2.0, 2.0));
    scene.finish();
    let mut regions = Vec::new();
    split::regions(&scene.quads, &mut regions);
    assert!(regions.is_empty());
}

#[test]
fn une_feuille_dans_le_flou_d_un_voile_garde_son_niveau() {
    let mut scene = Scene::default();
    scene.insert_primitive(plain(rect(0.0, 0.0, 1000.0, 800.0)));
    let veil = rect(0.0, 0.0, 1000.0, 800.0);
    // Le voile (flou) : rien d'habit, sa couleur en contenu, puis la feuille (un verre) DANS son contenu.
    scene.insert_primitive(mark(SentinelKind::Start, 5, veil));
    scene.insert_primitive(mark(SentinelKind::Habit, 5, veil));
    scene.insert_primitive(plain(veil)); // la couleur du voile
    glass(
        &mut scene,
        9,
        rect(300.0, 200.0, 400.0, 300.0),
        rect(320.0, 220.0, 100.0, 20.0),
    );
    scene.insert_primitive(mark(SentinelKind::End, 5, veil));
    scene.finish();
    let (targets, levels) = layers(&scene, &[5, 9]);
    assert_eq!(levels, vec![(5, 1), (9, 2)]);
    let sheet_text = scene
        .quads
        .iter()
        .position(|quad| quad.bounds == rect(320.0, 220.0, 100.0, 20.0))
        .expect("le texte de la feuille");
    assert_eq!(
        targets[sheet_text], 2,
        "le contenu de la feuille va dans SA couche, pas celle du voile"
    );
}

#[test]
fn le_verre_prend_la_forme_de_la_boite_d_ouverture_et_reste_coupe_net_ailleurs() {
    let glass = rect(100.0, 100.0, 300.0, 200.0);
    // L'ouverture : la boîte grandit depuis le coin haut droit (0,9 de la taille).
    let opening = rect(130.0, 100.0, 270.0, 180.0);
    assert_eq!(super::shape::shaped(&glass, &opening), opening);
    // Le défilement, le débord d'une feuille latérale : un seul côté rogné, la boîte entière.
    assert_eq!(super::shape::shaped(&glass, &rect(100.0, 150.0, 300.0, 400.0)), glass);
    assert_eq!(super::shape::shaped(&glass, &rect(0.0, 0.0, 380.0, 900.0)), glass);
    // Une découpe plus grande que le verre : rien ne change.
    assert_eq!(super::shape::shaped(&glass, &rect(0.0, 0.0, 2000.0, 2000.0)), glass);
}
