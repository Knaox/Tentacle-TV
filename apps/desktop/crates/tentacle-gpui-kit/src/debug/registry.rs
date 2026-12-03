//! Le REGISTRE du menu de débogage : ce que les zones y ont posé (actions, sections, badge, sonde
//! de lecture) et les traits de la plateforme — puis ce que la coquille en lit, DÉJÀ filtré par la
//! règle (`platform.rs`) : une action dont un besoin manque n'en sort pas.
use std::rc::Rc;

use gpui::{App, Global};

use super::{DebugAction, DebugBadge, DebugContext, DebugSection, PlatformTraits, ScreenHdr};

type Sections = Rc<dyn Fn(&App) -> Vec<DebugSection>>;
type Badge = Rc<dyn Fn(&App) -> Option<DebugBadge>>;
/// `(un lecteur à lire, la scène joue)`.
type PlaybackProbe = Rc<dyn Fn(&App) -> (bool, bool)>;

struct DebugRegistry {
    actions: Vec<DebugAction>,
    sections: Vec<Sections>,
    badge: Option<Badge>,
    playback: Option<PlaybackProbe>,
    platform: PlatformTraits,
    screen_hdr: ScreenHdr,
}

impl Default for DebugRegistry {
    fn default() -> Self {
        Self {
            actions: Vec::new(),
            sections: Vec::new(),
            badge: None,
            playback: None,
            platform: PlatformTraits::of_this_process(),
            screen_hdr: ScreenHdr::Unknown,
        }
    }
}

impl Global for DebugRegistry {}

/// Ajoute une action (la dernière d'un même identifiant l'emporte).
pub fn add_action(cx: &mut App, action: DebugAction) {
    let registry = cx.default_global::<DebugRegistry>();
    registry.actions.retain(|known| known.id != action.id);
    registry.actions.push(action);
}

/// Réserve une place de la référence : posée seulement si aucune zone n'a déjà pris cet
/// identifiant (celle qui viendra après la remplace par `add_action`).
pub fn offer(cx: &mut App, action: DebugAction) {
    let registry = cx.default_global::<DebugRegistry>();
    if !registry.actions.iter().any(|known| known.id == action.id) {
        registry.actions.push(action);
    }
}

/// Ajoute des sections au diagnostic (relues à chaque rafraîchissement du panneau).
pub fn add_sections(cx: &mut App, sections: impl Fn(&App) -> Vec<DebugSection> + 'static) {
    cx.default_global::<DebugRegistry>().sections.push(Rc::new(sections));
}

/// Le badge posé sur la vidéo (le lecteur) : `None` hors lecture.
pub fn set_badge(cx: &mut App, badge: impl Fn(&App) -> Option<DebugBadge> + 'static) {
    cx.default_global::<DebugRegistry>().badge = Some(Rc::new(badge));
}

/// La sonde de lecture (le lecteur) : `(un lecteur à lire, la scène joue)`.
pub fn set_playback_probe(cx: &mut App, probe: impl Fn(&App) -> (bool, bool) + 'static) {
    cx.default_global::<DebugRegistry>().playback = Some(Rc::new(probe));
}

/// Qui TIENT un trait le pose (la coquille : la capture ; le lecteur : l'interrupteur HDR).
pub fn update_platform(cx: &mut App, change: impl FnOnce(&mut PlatformTraits)) {
    change(&mut cx.default_global::<DebugRegistry>().platform);
}

/// L'état HDR de l'écran de la fenêtre, posé par qui sait le lire (la coquille sous Linux, KDE).
pub fn set_screen_hdr(cx: &mut App, screen: ScreenHdr) {
    cx.default_global::<DebugRegistry>().screen_hdr = screen;
}

/// L'état HDR de l'écran de la fenêtre, tel qu'il a été lu (INCONNU tant que personne ne l'a dit).
pub fn screen_hdr(cx: &App) -> ScreenHdr {
    cx.try_global::<DebugRegistry>()
        .map_or(ScreenHdr::Unknown, |registry| registry.screen_hdr)
}

/// Les traits de la plateforme ; le verre natif se relit à chaque fois (la coquille le découvre
/// après l'installation du menu).
pub fn platform_traits(cx: &App) -> PlatformTraits {
    let mut traits = cx
        .try_global::<DebugRegistry>()
        .map_or_else(PlatformTraits::of_this_process, |registry| registry.platform);
    traits.native_glass = crate::glass::setting::capable();
    traits
}

/// Ce que la règle reçoit, maintenant : la plateforme et l'état de la lecture.
pub fn context(cx: &App) -> DebugContext {
    let probe = cx
        .try_global::<DebugRegistry>()
        .and_then(|registry| registry.playback.clone());
    let (playing, on_stage) = probe.map_or((false, false), |probe| probe(cx));
    DebugContext {
        platform: platform_traits(cx),
        playing,
        on_stage,
    }
}

/// PUR : les actions qui EXISTENT dans ce contexte, dans leur ordre.
pub fn visible(actions: &[DebugAction], ctx: &DebugContext) -> Vec<DebugAction> {
    actions
        .iter()
        .filter(|action| ctx.has_all(action.needs))
        .cloned()
        .collect()
}

/// PUR : combien d'actions n'attendent qu'une lecture (« 5 options de plus pendant une lecture »).
pub fn waiting_for_playback(actions: &[DebugAction], ctx: &DebugContext) -> usize {
    actions
        .iter()
        .filter(|action| ctx.waits_for_playback(action.needs))
        .count()
}

/// Toutes les actions posées, visibles ou non (la coquille les filtre par `visible`).
pub fn actions(cx: &App) -> Vec<DebugAction> {
    cx.try_global::<DebugRegistry>()
        .map(|registry| registry.actions.clone())
        .unwrap_or_default()
}

/// Les sections des zones, dans l'ordre de leur pose (la coquille) ; une section sans ligne n'en sort pas.
pub fn sections(cx: &App) -> Vec<DebugSection> {
    let builders: Vec<Sections> = cx
        .try_global::<DebugRegistry>()
        .map(|registry| registry.sections.clone())
        .unwrap_or_default();
    builders
        .iter()
        .flat_map(|build| build(cx))
        .filter(|section| !section.lines.is_empty())
        .collect()
}

/// Le badge à poser sur la vidéo, s'il y en a un.
pub fn shown_badge(cx: &App) -> Option<DebugBadge> {
    let badge = cx.try_global::<DebugRegistry>()?.badge.clone()?;
    badge(cx)
}

#[cfg(test)]
mod tests {
    use super::super::{DebugGroup, Need, Os};
    use super::*;

    fn sample() -> Vec<DebugAction> {
        vec![
            DebugAction::switch("frames", DebugGroup::Display, "Compteur d'images", "f"),
            DebugAction::switch("liquid-glass", DebugGroup::Display, "Liquid Glass", "l").needs(&[Need::NativeGlass]),
            DebugAction::switch("passthrough", DebugGroup::Display, "Passthrough HDR", "p").needs(&[Need::Playback]),
            DebugAction::switch("hdr-allow", DebugGroup::Display, "Bascule HDR", "h").needs(&[Need::HdrSwitch]),
            DebugAction::button("jellyfin-outage", DebugGroup::Failures, "Panne de Jellyfin", "j")
                .needs(&[Need::StagePlayback]),
        ]
    }

    fn ids(actions: &[DebugAction]) -> Vec<&'static str> {
        actions.iter().map(|action| action.id).collect()
    }

    #[test]
    fn an_action_missing_a_need_is_not_shown() {
        let mut ctx = DebugContext::idle(PlatformTraits::bare(Os::Linux));
        assert_eq!(ids(&visible(&sample(), &ctx)), ["frames"]);
        ctx.playing = true;
        assert_eq!(ids(&visible(&sample(), &ctx)), ["frames", "passthrough"]);
        ctx.on_stage = true;
        assert_eq!(
            ids(&visible(&sample(), &ctx)),
            ["frames", "passthrough", "jellyfin-outage"]
        );
    }

    #[test]
    fn what_only_lacks_a_playback_is_counted() {
        let linux = DebugContext::idle(PlatformTraits::bare(Os::Linux));
        // Le passthrough et la panne simulée attendent une lecture ; le verre et la bascule HDR n'existent pas ici.
        assert_eq!(waiting_for_playback(&sample(), &linux), 2);
        let playing = DebugContext {
            playing: true,
            on_stage: true,
            ..linux
        };
        assert_eq!(waiting_for_playback(&sample(), &playing), 0);
    }
}
