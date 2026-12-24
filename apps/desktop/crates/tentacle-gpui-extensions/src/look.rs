//! L'HABIT des vues : ce qu'un ton, une icône, un style de texte du contrat deviennent avec les
//! jetons du kit. Le contrat nomme (`tone: "warning"`, `icon: "clock"`) ; l'app habille — sombre
//! et clair, toujours par la palette, jamais une couleur en dur.
use gpui::{Div, ElementId, Rgba, SharedString, div, prelude::*, px};
use tentacle_client::{ViewAction, ViewActionTone, ViewBadge, ViewDo, ViewTitleAct, ViewTone};
use tentacle_gpui_kit::components::ButtonVariant;
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, icon};

pub use crate::look_more::{badge_on_media, meta_row, tracked};

/// L'icône du kit pour un nom du contrat (`docs/EXTENSIONS-VUES.md` § 3) ou d'un manifeste.
pub fn glyph(name: &str) -> Option<Icon> {
    Some(match name {
        "alert" => Icon::Warning,
        "bell" => Icon::Bell,
        "calendar" => Icon::CalendarBlank,
        "check" => Icon::Check,
        "chevron-right" => Icon::CaretRight,
        "clock" => Icon::Clock,
        "compass" => Icon::Compass,
        "copy" => Icon::Copy,
        "edit" => Icon::PencilSimple,
        "external" => Icon::ArrowSquareOut,
        "eye" => Icon::Eye,
        "eye-off" => Icon::EyeSlash,
        "film" => Icon::FilmStrip,
        "filter" => Icon::Funnel,
        "folder" => Icon::FolderSimple,
        "heart" => Icon::Heart,
        "inbox" => Icon::Package,
        "sliders" => Icon::SlidersHorizontal,
        "grid" => Icon::SquaresFour,
        "plug" => Icon::Plugs,
        "info" => Icon::Info,
        "key" => Icon::Key,
        "link" => Icon::Link,
        "layers" => Icon::Stack,
        "list" => Icon::List,
        "lock" => Icon::Lock,
        "music" => Icon::MusicNotes,
        "pause" => Icon::Pause,
        "play" => Icon::Play,
        "plus" => Icon::Plus,
        "refresh" => Icon::ArrowsClockwise,
        "search" => Icon::MagnifyingGlass,
        "server" => Icon::HardDrives,
        "settings" => Icon::Gear,
        "sparkle" => Icon::Sparkle,
        "star" => Icon::Star,
        "trash" => Icon::Trash,
        // L'écran sur pied de CEF (`TvIcon`), pas le téléviseur à antennes.
        "tv" => Icon::Monitor,
        "user" => Icon::User,
        "users" => Icon::Users,
        "x" => Icon::X,
        _ => return None,
    })
}

/// L'icône d'un geste : celle que la vue nomme, sinon — pour un geste de l'APP sur un titre — celle
/// que l'app donne partout à ce geste (le signet de Ma liste, le cœur, l'étoile de la note).
pub fn action_glyph(action: &ViewAction) -> Option<Icon> {
    action.icon.as_deref().and_then(glyph).or(match &action.action {
        ViewDo::Title { act, .. } => Some(match act {
            ViewTitleAct::Watchlist => Icon::BookmarkSimple,
            ViewTitleAct::Like => Icon::Heart,
            ViewTitleAct::Rate => Icon::Star,
            ViewTitleAct::Play => Icon::PlayFill,
            ViewTitleAct::Trailer => Icon::FilmSlate,
            ViewTitleAct::Open => Icon::Info,
        }),
        _ => None,
    })
}

/// L'habit d'un bouton pour le ton d'un geste.
pub fn button_variant(tone: ViewActionTone) -> ButtonVariant {
    match tone {
        // L'action principale d'une vue : le dégradé de marque (« Demander »).
        ViewActionTone::Primary => ButtonVariant::Play,
        ViewActionTone::Secondary => ButtonVariant::Soft,
        ViewActionTone::Danger => ButtonVariant::Danger,
        ViewActionTone::Quiet => ButtonVariant::Ghost,
    }
}

/// Les trois couleurs d'un ton : l'encre franche (filet, icône, valeur), le fond et l'encre d'une pastille.
#[derive(Clone, Copy)]
pub struct ToneInk {
    pub strong: Rgba,
    pub fill: Rgba,
    pub ink: Rgba,
}

pub fn tone(tone: ViewTone) -> ToneInk {
    let p = theme::palette();
    match tone {
        ViewTone::Neutral => ToneInk {
            strong: p.text_secondary,
            fill: p.fill_soft,
            ink: p.text_secondary,
        },
        ViewTone::Info => ToneInk {
            strong: p.status_info,
            fill: p.status_info_bg,
            ink: p.status_info_fg,
        },
        ViewTone::Success => ToneInk {
            strong: p.status_success,
            fill: p.status_success_bg,
            ink: p.status_success_fg,
        },
        ViewTone::Warning => ToneInk {
            strong: p.status_warning,
            fill: p.status_warning_bg,
            ink: p.status_warning_fg,
        },
        ViewTone::Danger => ToneInk {
            strong: p.status_error,
            fill: p.status_error_bg,
            ink: p.status_error_fg,
        },
        // La marque : l'état « demandé » de la référence (violet clair sur un violet lavé).
        // `--vg-requested-fg` de la référence : violet clair sur le sombre (#C4B5FD), violet foncé sur le clair
        // (#6D28D9) — l'encre de la marque, éclaircie ou foncée selon le thème.
        ViewTone::Brand => {
            let ink = match theme::mode() {
                theme::ThemeMode::Light => p.brand_dark,
                _ => lighten(p.brand_light, 0.4),
            };
            ToneInk {
                strong: ink,
                fill: p.brand_soft,
                ink,
            }
        }
    }
}

/// Une couleur rapprochée du blanc (`amount` : 0 rien, 1 blanc).
fn lighten(color: Rgba, amount: f32) -> Rgba {
    let mix = |c: f32| c + (1.0 - c) * amount;
    Rgba {
        r: mix(color.r),
        g: mix(color.g),
        b: mix(color.b),
        a: color.a,
    }
}

/// L'encre d'un texte au ton donné (neutre : l'encre donnée).
pub fn tone_text(value: ViewTone, neutral: Rgba) -> Rgba {
    match value {
        ViewTone::Neutral => neutral,
        other => tone(other).strong,
    }
}

/// Une pastille (`{ label, tone }`) : 22 de haut, 11 demi-gras, en pilule.
/// Une pastille (`StateBadge` de la référence, variante `chip`) : son icône de 14 devant le mot, s'il y en a une.
pub fn badge(badge: &ViewBadge) -> Div {
    let ink = tone(badge.tone);
    let glyph = named_icon(badge.icon.as_deref(), 14.0, ink.ink).map(|glyph| glyph.flex_none());
    pill_frame(ink)
        .gap(px(4.0))
        .children(glyph)
        .child(div().min_w_0().truncate().child(badge.label.clone()))
}

pub fn pill(label: impl Into<SharedString>, ink: ToneInk) -> Div {
    pill_frame(ink).child(div().min_w_0().truncate().child(label.into()))
}

/// Le cadre d'une pastille (22 de haut, `px-2`, 11 demi-gras), sans son contenu.
fn pill_frame(ink: ToneInk) -> Div {
    div()
        .h(px(22.0))
        .px(px(8.0))
        .flex()
        .items_center()
        .rounded(theme::RADIUS_PILL)
        .bg(ink.fill)
        .text_color(ink.ink)
        .max_w_full()
        .text_size(px(11.0))
        .font_weight(WEIGHT_SEMIBOLD)
}

/// Une rangée de pastilles (rien si la liste est vide).
pub fn badges(list: &[ViewBadge]) -> Option<Div> {
    (!list.is_empty()).then(|| {
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(6.0))
            .children(list.iter().map(badge))
    })
}

/// Des faits courts séparés par un point médian (« 13 titres · Demandé hier »).
pub fn meta_line(parts: &[String]) -> Option<String> {
    (!parts.is_empty()).then(|| parts.join(" · "))
}

/// L'icône d'un nom du contrat, à la taille et à l'encre données (rien si le nom est inconnu).
pub fn named_icon(name: Option<&str>, size: f32, ink: Rgba) -> Option<gpui::Svg> {
    name.and_then(glyph).map(|glyph| icon(glyph, px(size), ink))
}

/// Un identifiant d'élément bâti de la clé d'un nœud et d'un suffixe (stable d'une relecture à l'autre).
pub fn id(key: &str, suffix: &str) -> ElementId {
    ElementId::Name(SharedString::from(format!("ext-{key}-{suffix}")))
}

#[cfg(test)]
mod tests {
    use super::glyph;

    #[test]
    fn every_icon_of_the_contract_has_a_glyph() {
        let names = "alert bell calendar check chevron-right clock copy edit external eye eye-off film filter folder \
                     heart info key link list lock music pause play plus refresh search server settings star trash \
                     tv user users x compass layers inbox sparkle";
        for name in names.split_whitespace() {
            assert!(glyph(name).is_some(), "{name}");
        }
        assert!(glyph("inconnue").is_none());
    }
}
