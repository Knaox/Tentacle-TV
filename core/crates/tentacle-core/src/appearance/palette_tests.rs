//! LES HUIT THÈMES NE BOUGENT PAS : chaque couleur, en sombre et en clair, est celle qu'avait le bureau de la
//! 1.60.0 (`palettes.golden.json`, relevé sur son code avant que la peau descende ici).
use std::collections::BTreeMap;

use serde_json::{Map, Value};

use super::{Handheld, Palette, Place, Schemes, Skin, themes};

type Golden = BTreeMap<String, BTreeMap<String, Map<String, Value>>>;

fn written(palette: &Palette) -> Map<String, Value> {
    match serde_json::to_value(palette) {
        Ok(Value::Object(colors)) => colors,
        other => panic!("{other:?}"),
    }
}

#[test]
fn every_color_of_every_theme_is_the_one_of_the_desktop() {
    let golden: Golden = serde_json::from_str(include_str!("palettes.golden.json")).unwrap();
    assert_eq!(golden.len(), themes::READY.len());
    for theme in &themes::READY {
        for (scheme, palette) in [("dark", theme.skin.palette(false)), ("light", theme.skin.palette(true))] {
            let (now, was) = (written(&palette), &golden[theme.id][scheme]);
            assert_eq!(now.len(), was.len());
            for (role, color) in was {
                assert_eq!(&now[role], color, "{} · {scheme} · {role}", theme.id);
            }
        }
    }
}

/// `Palette::default()` est transparente : une couleur oubliée par le calcul se verrait ici.
#[test]
fn no_role_is_left_unpainted() {
    for skin in [Skin::BRAND, Skin::GRAPHITE] {
        let schemes = Schemes::of(&Handheld::of(Place::Own, skin, None, Default::default()));
        for (scheme, colors) in [("sombre", schemes.dark), ("clair", schemes.light)] {
            let Ok(Value::Object(colors)) = serde_json::to_value(colors) else {
                panic!("un objet plat")
            };
            for (role, color) in colors.iter().filter(|(role, _)| *role != "action") {
                assert_ne!(color, "#00000000", "{scheme} · {role}");
            }
        }
    }
}

/// « Aucun voile blanc en clair » : ce qui se pose sur une page claire est sombre et léger, et la page garde
/// un souffle de sa teinte.
#[test]
fn nothing_whitens_a_light_page() {
    for theme in &themes::READY {
        let p = theme.skin.palette(true);
        for veil in [
            p.fill_faint,
            p.fill_subtle,
            p.fill_soft,
            p.fill_medium,
            p.fill_strong,
            p.border_subtle,
        ] {
            assert!(veil.r.max(veil.g).max(veil.b) < 0.3, "{} : {veil:?}", theme.id);
        }
        assert_ne!(p.surface_0.to_hex(), "#ffffff");
    }
}
