//! LES THÈMES : huit prêts, un à soi, et le CODE qui les partage (`mue-298-68-330-150-77` : la
//! teinte et l'intensité du fond, la teinte, l'intensité et la clarté de la couleur vive). PUR.
use super::skin::Skin;

/// Un thème prêt. Son nom se lit par la clé i18n `theme.<id>` (espace du bureau).
#[derive(Clone, Copy, Debug)]
pub struct ReadyTheme {
    pub id: &'static str,
    pub skin: Skin,
}

const fn ready(id: &'static str, skin: Skin) -> ReadyTheme {
    ReadyTheme { id, skin }
}

/// Les huit, dans l'ordre où ils se présentent ; le premier est celui d'office.
pub const READY: [ReadyTheme; 8] = [
    ready("ink", Skin::BRAND),
    ready("lagoon", Skin::new(214.0, 0.066, 188.0, 0.125, 0.84)),
    ready("abyss", Skin::new(264.0, 0.09, 236.0, 0.13, 0.79)),
    ready("moss", Skin::new(152.0, 0.05, 126.0, 0.18, 0.86)),
    ready("gold", Skin::new(76.0, 0.022, 86.0, 0.15, 0.86)),
    ready("ember", Skin::new(34.0, 0.062, 50.0, 0.18, 0.77)),
    ready("cherry", Skin::new(8.0, 0.075, 12.0, 0.175, 0.73)),
    ready("silver", Skin::new(270.0, 0.006, 270.0, 0.004, 0.93)),
];

const PREFIX: &str = "mue-";

/// Le code d'une peau, à partager ou à garder.
pub fn code(skin: Skin) -> String {
    let skin = skin.clamped();
    // 359,6° s'écrit 0 : une teinte de 360 serait refusée à la lecture.
    let hue = |v: f32| v.round() as u32 % 360;
    let part = |v: f32, scale: f32| (v * scale).round() as u32;
    format!(
        "{PREFIX}{}-{}-{}-{}-{}",
        hue(skin.hue),
        part(skin.chroma, 1000.0),
        hue(skin.key_hue),
        part(skin.key_chroma, 1000.0),
        part(skin.key_light, 100.0)
    )
}

/// Lit un code. Un code faux (un nombre qui manque, hors de ses bornes, une lettre) est REFUSÉ :
/// `None`, et rien ne change. Espaces autour et majuscules passent.
pub fn parse(text: &str) -> Option<Skin> {
    let text = text.trim().to_ascii_lowercase();
    let mut parts = text.strip_prefix(PREFIX)?.split('-');
    let mut next = |low: f32, high: f32| {
        let raw = parts.next()?;
        // Trois chiffres au plus, sans signe : `parse` prendrait « +5 ».
        let digits = (1..=3).contains(&raw.len()) && raw.bytes().all(|b| b.is_ascii_digit());
        let value: f32 = digits.then(|| raw.parse().ok())??;
        (low..=high).contains(&value).then_some(value)
    };
    let (light_low, light_high) = Skin::KEY_LIGHT;
    let skin = Skin::new(
        next(0.0, 359.0)?,
        next(0.0, Skin::MAX_CHROMA * 1000.0)? / 1000.0,
        next(0.0, 359.0)?,
        next(0.0, Skin::MAX_KEY_CHROMA * 1000.0)? / 1000.0,
        next((light_low * 100.0).round(), light_high * 100.0 + 0.01)? / 100.0,
    );
    parts.next().is_none().then_some(skin)
}

/// Le thème prêt qui porte exactement cette peau (celui qui se coche) ; `None` : un thème à soi.
pub fn ready_of(skin: Skin) -> Option<&'static ReadyTheme> {
    let wanted = code(skin);
    READY.iter().find(|theme| code(theme.skin) == wanted)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_brand_code_is_the_one_of_the_mockup() {
        assert_eq!(code(Skin::BRAND), "mue-298-68-330-150-77");
        assert_eq!(parse("mue-298-68-330-150-77"), Some(Skin::BRAND));
        assert_eq!(parse("  MUE-298-68-330-150-77 \n"), Some(Skin::BRAND));
    }

    #[test]
    fn every_ready_theme_comes_back_from_its_code() {
        for theme in &READY {
            let back = parse(&code(theme.skin)).unwrap_or_else(|| panic!("{} : {}", theme.id, code(theme.skin)));
            assert_eq!(code(back), code(theme.skin));
            assert_eq!(ready_of(back).map(|found| found.id), Some(theme.id));
        }
        assert!(ready_of(Skin::new(1.0, 0.01, 2.0, 0.1, 0.8)).is_none());
    }

    #[test]
    fn a_wrong_code_is_refused() {
        for wrong in [
            "",
            "mue-",
            "mue-298-68-330-150",
            "mue-298-68-330-150-77-1",
            "mue-360-68-330-150-77",
            "mue-298-101-330-150-77",
            "mue-298-68-330-201-77",
            "mue-298-68-330-150-40",
            "mue-298-68-330-150-99",
            "mue-298-68-330-+15-77",
            "mue-298-68-330-1.5-77",
            "mue--298-68-330-150-77",
            "mue-29é-68-330-150-77",
            "mue-99999999999-68-330-150-77",
            "encre-298-68-330-150-77",
        ] {
            assert_eq!(parse(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn a_hue_that_rounds_to_a_full_turn_stays_readable() {
        let skin = Skin {
            hue: 359.7,
            ..Skin::BRAND
        };
        assert_eq!(parse(&code(skin)).map(|s| s.hue), Some(0.0));
    }
}
