//! Les signes des rubriques, dans le sommaire (`SettingsShell` du kit dessine le reste).
use tentacle_gpui_kit::Icon;

/// L'icône d'une rubrique, au repos puis ouverte.
pub fn section_icons(id: &str) -> (Icon, Icon) {
    match id {
        "playback" => (Icon::Play, Icon::PlayFill),
        "languages" => (Icon::Translate, Icon::TranslateFill),
        "downloads" => (Icon::DownloadSimple, Icon::DownloadSimpleFill),
        "appearance" => (Icon::Palette, Icon::PaletteFill),
        "personalization" => (Icon::House, Icon::HouseFill),
        "family" => (Icon::Users, Icon::UsersFill),
        _ => (Icon::ShieldCheck, Icon::ShieldCheckFill),
    }
}
