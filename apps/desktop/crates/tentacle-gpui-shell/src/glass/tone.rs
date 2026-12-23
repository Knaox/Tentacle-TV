//! Le TON d'une surface de verre (`theme/glass/backdropTone.ts` de la référence) : clair ou sombre
//! selon ce qui est DESSOUS, d'où sa matière et l'encre de ses glyphes (`lgLegibility.css`).
//!
//! Régime « surface » de la référence : un menu, une feuille, un avis est mesuré UNE fois, ouvert
//! (opaque), et son ton est tenu ; remesuré seulement quand le thème change. Seuils en luminance
//! relative avec hystérésis : clair au-dessus de 0,28, sombre au-dessous de 0,18, sinon le ton
//! d'avant (au départ, celui du thème). La barre n'a pas de ton mesuré (la référence non plus) ;
//! un flou de voile non plus ; un verre forcé sombre (le lecteur) l'est déjà ; un panneau givré
//! (`.lg-content-frosted`) garde le ton du thème et relève seulement ses encres faibles.
use std::collections::HashMap;

use gpui::{Hsla, Rgba};
use gpui_apple::metal_renderer::glass_split::{InkMap, LiveGlass};
use tentacle_gpui_kit::glass::{GlassRole, ink, spec_of};
use tentacle_gpui_kit::theme::{self, ThemeMode};

/// Au-dessus : clair dessous (glyphes sombres).
pub const TONE_LIGHT_ABOVE: f32 = 0.28;
/// En dessous : sombre dessous (glyphes clairs). Entre les deux : on garde.
pub const TONE_DARK_BELOW: f32 = 0.18;

/// Le ton suivant d'après une luminance mesurée (vrai : sombre). PUR, testé.
pub fn next_tone(previous_dark: bool, luminance: f32) -> bool {
    if luminance >= TONE_LIGHT_ABOVE {
        false
    } else if luminance <= TONE_DARK_BELOW {
        true
    } else {
        previous_dark
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Unmeasured,
    Pending,
    Done,
}

#[derive(Clone, Copy)]
struct Tone {
    dark: bool,
    /// Le thème quand il a été mesuré (un autre thème : on remesure).
    theme_dark: bool,
    state: State,
}

#[derive(Default)]
pub(crate) struct Tones(HashMap<u32, Tone>);

fn theme_dark() -> bool {
    theme::mode() == ThemeMode::Dark
}

/// Le ton d'une SURFACE suit-il son dessous ? Non (I-8, 30/11) : comme chez Apple, une GRANDE
/// surface (menu, popover, panneau, feuille) ne bascule jamais entre clair et sombre — « distrayant
/// sur une grande surface » (WWDC25, « Meet Liquid Glass ») ; seuls les petits éléments basculent.
/// Basculée au clair sur des affiches blanches, la liste « Plateformes » d'un thème sombre devenait
/// un aplat crème où ses cases (des fonds, pas des glyphes : jamais remappées) disparaissaient. Le
/// ton du THÈME, et une matière assez dense pour rester lisible sur tout dessous (`ink::surface_material`).
/// Banc : `TENTACLE_SURFACE_TONE=measured` rejoue la mesure d'avant (régime « surface » de la référence).
fn surfaces_measured() -> bool {
    use std::sync::OnceLock;
    static MEASURED: OnceLock<bool> = OnceLock::new();
    *MEASURED.get_or_init(|| std::env::var("TENTACLE_SURFACE_TONE").is_ok_and(|v| v == "measured"))
}

/// Une surface qui a un ton mesuré (ni barre, ni contrôle, ni flou, ni verre forcé sombre, ni
/// panneau givré : celui-là garde le ton du thème, `.lg-content-frosted`) — au banc seulement
/// (`surfaces_measured`).
fn toned(id: u32) -> bool {
    surfaces_measured()
        && spec_of(id).is_none_or(|spec| spec.role == GlassRole::Surface && !spec.blur && !spec.dark && !spec.frosted)
}

impl Tones {
    /// Les surfaces à mesurer : ouvertes (opaques), jamais mesurées dans ce thème, rien en route.
    pub(crate) fn wanted(&mut self, live: &[LiveGlass]) -> Vec<u32> {
        let theme = theme_dark();
        self.0.retain(|id, _| live.iter().any(|glass| glass.region.id == *id));
        let mut ids = Vec::new();
        for glass in live.iter().filter(|g| g.region.opacity >= 0.95 && toned(g.region.id)) {
            let id = glass.region.id;
            let fresh = Tone {
                dark: theme,
                theme_dark: theme,
                state: State::Unmeasured,
            };
            let entry = self.0.entry(id).or_insert(fresh);
            if entry.theme_dark != theme {
                *entry = fresh;
            }
            if entry.state == State::Unmeasured {
                entry.state = State::Pending;
                ids.push(id);
            }
        }
        ids
    }

    pub(crate) fn measured(&mut self, done: &[(u32, f32)]) {
        for (id, luminance) in done {
            if let Some(tone) = self.0.get_mut(id).filter(|tone| tone.state == State::Pending) {
                tone.dark = next_tone(tone.dark, *luminance);
                tone.state = State::Done;
                log::debug!(
                    "[liquid-glass] ton de {id:06x} : luminance {luminance:.3} → {}",
                    if tone.dark { "sombre" } else { "clair" }
                );
            }
        }
    }

    /// Le ton de ce verre : forcé sombre, mesuré, sinon celui du thème.
    pub(crate) fn dark(&self, id: u32) -> bool {
        if spec_of(id).is_some_and(|spec| spec.dark) {
            return true;
        }
        let theme = theme_dark();
        match self.0.get(&id) {
            Some(tone) if toned(id) && tone.state == State::Done && tone.theme_dark == theme => tone.dark,
            _ => theme,
        }
    }

    /// Les encres du contenu d'une surface (`lgLegibility.css`) : celles des DEUX thèmes → celles
    /// de son ton. La barre et le flou n'en ont pas ; une plaque garde les siennes, prouvées lisibles.
    pub(crate) fn inks(&self, id: u32) -> Option<InkMap> {
        let spec = spec_of(id);
        if spec.is_some_and(|spec| spec.role != GlassRole::Surface || spec.blur || spec.plated) {
            return None;
        }
        if spec.is_some_and(|spec| spec.frosted) {
            return Some(frosted_inks());
        }
        let dark = self.dark(id);
        // Les encres d'une SURFACE (`--lg-surface-glyph-on-*`), plus franches que celles d'un contrôle.
        let (primary, secondary, danger) = ink::surface_inks(dark);
        // Les encres du THÈME COURANT seulement (la référence redéfinit ses `--text-*`) : une encre
        // d'un autre ton posée exprès (l'étiquette sombre d'un bouton clair) garde la sienne.
        let mut entries: Vec<(Hsla, Hsla)> = Vec::new();
        let mut map = |from: Rgba, to: Rgba| entries.push((from.into(), to.into()));
        let p = theme::palette();
        map(p.text_primary, primary);
        map(p.text_secondary, secondary);
        map(p.text_tertiary, secondary);
        map(p.text_quaternary, secondary);
        map(p.status_error_fg, danger);
        map(ink::section_label(), ink::section_label_on(dark));
        Some(InkMap { entries })
    }
}

/// Un panneau givré (`paneContent.css`) : le primaire du thème reste, les encres faibles
/// (secondaire, tertiaire, quaternaire) montent à `--lg-frost-glyph-secondary`.
fn frosted_inks() -> InkMap {
    let p = theme::palette();
    let lifted: Hsla = ink::frost_glyph_secondary().into();
    InkMap {
        entries: [p.text_secondary, p.text_tertiary, p.text_quaternary]
            .into_iter()
            .map(|from| (from.into(), lifted))
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::next_tone;

    #[test]
    fn seuils_et_hysteresis_de_la_reference() {
        assert!(!next_tone(true, 0.30));
        assert!(next_tone(false, 0.10));
        assert!(next_tone(true, 0.22));
        assert!(!next_tone(false, 0.22));
    }
}
