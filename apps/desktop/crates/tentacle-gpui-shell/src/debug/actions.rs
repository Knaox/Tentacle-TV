//! Les ACTIONS que la coquille met elle-même au menu de débogage (les zones ajoutent les leurs par
//! `kit::debug::add_action` : le lecteur ses bascules de mpv, sa page d'essai et ses pannes
//! simulées) — et l'ORDRE de toutes dans le menu.
//!
//! Chaque action dit ses BESOINS : celle qui ne peut pas agir sur ce système n'est pas montrée
//! (le verre natif hors de macOS 26, la capture sans moyen de capturer). Les places que la
//! référence réservait sans pouvoir les tenir (« Lecteur mpv coupé », « Vider le journal réseau »,
//! « Capturer la surface ») ne sont plus posées : une ligne grisée n'apprenait rien.
use tentacle_gpui_kit::debug::{self, DebugAction, DebugGroup, DebugStatus, Need};
use tentacle_gpui_kit::glass::setting;
use tentacle_gpui_kit::theme::{FilmMode, choice, live, themes};
use tentacle_gpui_kit::{i18n, theme};

/// L'ordre du menu, groupe par groupe (une action inconnue d'ici va à la fin de son groupe).
const ORDER: &[&str] = &[
    // Application
    "update",
    "notices",
    "capture",
    "whats-new",
    // Affichage
    "theme",
    "skin",
    "film-colors",
    "lang",
    "liquid-glass",
    "frames",
    "hdr-badge",
    "hdr-allow",
    "passthrough",
    "tone-mapping",
    "gamut",
    "shown",
    // Lecteur
    "local-file",
    "hwdec",
    // Pannes simulées
    "mpv-fail",
    "jellyfin-outage",
];

/// PUR : les actions dans l'ordre du menu (tri stable : les inconnues gardent leur ordre de pose).
pub fn ordered(mut actions: Vec<DebugAction>) -> Vec<DebugAction> {
    let rank = |action: &DebugAction| ORDER.iter().position(|id| *id == action.id).unwrap_or(ORDER.len());
    actions.sort_by_key(rank);
    actions
}

/// Les actions de la coquille. PUR à la construction (testé par plateforme).
pub fn build() -> Vec<DebugAction> {
    vec![
        DebugAction::button("update", DebugGroup::App, "Pop-up de mise à jour", "u")
            .hint("Montre le vrai écran des mises à jour, dans l'état choisi. Rien n'est téléchargé ni installé.")
            .choices(crate::update_ui::demo::CHOICES)
            .status(|cx| DebugStatus::on(crate::update_ui::demo::active(cx)))
            .run(|choice, _, cx| crate::update_ui::demo::show(choice, cx)),
        DebugAction::button("capture", DebugGroup::App, "Capturer l'interface", "c")
            .hint("Un PNG de la fenêtre dans le dossier temporaire ; son chemin est dit au pied et copié. La vidéo, une couche sous la fenêtre, n'y entre que par l'outil du bureau.")
            .needs(&[Need::UiCapture])
            .status(|cx| DebugStatus::value(super::capture::short(debug::platform_traits(cx).ui_capture)))
            .run(|_, window, cx| super::capture::run(window, cx)),
        DebugAction::switch("theme", DebugGroup::Display, "Thème clair", "s")
            .hint("Clair ou sombre, en direct, pour ce lancement : le réglage de l'appareil n'est pas touché.")
            .status(|_| DebugStatus::on(theme::mode() == theme::ThemeMode::Light))
            .run(|_, _, cx| {
                let next = match theme::mode() {
                    theme::ThemeMode::Light => theme::ThemeMode::Dark,
                    theme::ThemeMode::Dark => theme::ThemeMode::Light,
                };
                theme::set_mode(next, cx);
                format!(
                    "thème {} (ce lancement seulement)",
                    if next == theme::ThemeMode::Light { "clair" } else { "sombre" }
                )
            }),
        DebugAction::button("lang", DebugGroup::Display, "Langue", "a")
            .hint("Français ou anglais, en direct, pour ce lancement : le réglage de l'appareil n'est pas touché.")
            .status(|_| DebugStatus::value(i18n::current_lang().code()))
            .run(|_, _, cx| {
                let next = match i18n::current_lang() {
                    i18n::Lang::Fr => i18n::Lang::En,
                    i18n::Lang::En => i18n::Lang::Fr,
                };
                i18n::set_lang(next, cx);
                format!("langue : {} (ce lancement seulement)", next.code())
            }),
        DebugAction::switch("liquid-glass", DebugGroup::Display, "Liquid Glass (Tentacle)", "l")
            .hint("Le réglage de Réglages › Apparence, basculé d'ici — utile en pleine lecture, où les réglages sont hors d'atteinte.")
            .needs(&[Need::NativeGlass])
            .status(|cx| DebugStatus::on(setting::setting_on(cx)))
            .run(|_, _, cx| {
                let next = !setting::setting_on(cx);
                setting::set_setting(next, cx);
                format!("Liquid Glass {} (réglage de l'appareil)", if next { "allumé" } else { "coupé" })
            }),
        DebugAction::switch("frames", DebugGroup::Display, "Compteur d'images", "f")
            .hint("i/s, p50 / p95, part au-delà de 8,3 ms, pire image (fausse toute mesure au repos).")
            .status(|_| DebugStatus::on(super::meter::shown()))
            .run(|_, _, cx| {
                super::meter::set_shown(!super::meter::shown());
                cx.refresh_windows();
                if super::meter::shown() {
                    "compteur affiché"
                } else {
                    "compteur retiré"
                }
                .to_owned()
            }),
        DebugAction::switch("hdr-badge", DebugGroup::Display, "Badge HDR sur la vidéo", "b")
            .hint("Pendant une lecture, un petit badge dans le coin de la vidéo : HDR, SDR, HDR → SDR (tone-mapping) ou HDR ? (sortie non dite).")
            .status(|cx| DebugStatus::on(super::badge::wanted(cx)))
            .run(|_, _, cx| {
                let next = !super::badge::wanted(cx);
                super::badge::set_wanted(next, cx);
                cx.refresh_windows();
                if next { "badge HDR affiché pendant la lecture" } else { "badge HDR retiré" }.to_owned()
            }),
    ]
}

/// Les couleurs (« Mue ») : le thème du profil et ce qui se passe avec un film — les vrais réglages,
/// en attendant et à côté de la page Apparence.
fn colors() -> [DebugAction; 2] {
    [
        DebugAction::button("skin", DebugGroup::Display, "Thème de couleurs", "m")
            .hint("Les huit thèmes prêts. Le choix est gardé pour ce profil, comme dans les réglages.")
            .choices(&[
                ("ink", "Encre"),
                ("lagoon", "Lagon"),
                ("abyss", "Abysse"),
                ("moss", "Mousse"),
                ("gold", "Or noir"),
                ("ember", "Braise"),
                ("cherry", "Cerise"),
                ("silver", "Argent"),
            ])
            .status(|_| DebugStatus::value(choice::current_code()))
            .run(|id, _, cx| {
                if let Some(ready) = themes::READY.iter().find(|ready| Some(ready.id) == id) {
                    choice::choose(ready.skin, cx);
                }
                format!("thème {}", choice::current_code())
            }),
        DebugAction::button("film-colors", DebugGroup::Display, "Quand un film est à l'écran", "k")
            .hint("Garder mon thème, mélanger, prendre ses couleurs. Gardé pour ce profil.")
            .choices(&[("keep", "Garder"), ("blend", "Mélanger"), ("take", "Prendre")])
            .status(|_| DebugStatus::value(live::film_mode().id()))
            .run(|id, _, cx| {
                if let Some(mode) = id.and_then(FilmMode::from_id) {
                    choice::choose_film_mode(mode, cx);
                }
                format!("avec un film : {}", live::film_mode().id())
            }),
    ]
}

pub fn install(cx: &mut gpui::App) {
    let notices = super::notices::action(cx);
    for action in build().into_iter().chain(colors()).chain([notices]) {
        debug::add_action(cx, action);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tentacle_gpui_kit::debug::{DebugContext, Os, PlatformTraits, UiCapture, visible};

    fn ids(platform: PlatformTraits) -> Vec<&'static str> {
        visible(&ordered(build()), &DebugContext::idle(platform))
            .iter()
            .map(|action| action.id)
            .collect()
    }

    #[test]
    fn linux_shows_nothing_it_cannot_do() {
        let kde = PlatformTraits {
            wayland: true,
            ui_capture: UiCapture::Compositor,
            ..PlatformTraits::bare(Os::Linux)
        };
        assert_eq!(ids(kde), ["update", "capture", "theme", "lang", "frames", "hdr-badge"]);
        // Sans outil de capture (un autre bureau) : pas de capture non plus.
        let bare = PlatformTraits::bare(Os::Linux);
        assert_eq!(ids(bare), ["update", "theme", "lang", "frames", "hdr-badge"]);
    }

    #[test]
    fn the_glass_switch_exists_only_where_the_glass_can_be_laid() {
        let tahoe = PlatformTraits {
            native_glass: true,
            ui_capture: UiCapture::Offscreen,
            ..PlatformTraits::bare(Os::MacOs)
        };
        assert_eq!(
            ids(tahoe),
            [
                "update",
                "capture",
                "theme",
                "lang",
                "liquid-glass",
                "frames",
                "hdr-badge"
            ]
        );
        assert!(!ids(PlatformTraits::bare(Os::MacOs)).contains(&"liquid-glass"));
        assert!(!ids(PlatformTraits::bare(Os::Windows)).contains(&"liquid-glass"));
    }

    #[test]
    fn the_menu_order_is_the_table_and_unknown_actions_go_last() {
        let mixed = vec![
            DebugAction::button("inconnue", DebugGroup::App, "Autre", "z"),
            DebugAction::button("hwdec", DebugGroup::Player, "Décodage", "d"),
            DebugAction::button("update", DebugGroup::App, "Mise à jour", "u"),
            DebugAction::button("local-file", DebugGroup::Player, "Fichier", "o"),
        ];
        let ids: Vec<&str> = ordered(mixed).iter().map(|action| action.id).collect();
        assert_eq!(ids, ["update", "local-file", "hwdec", "inconnue"]);
    }

    #[test]
    fn the_shell_letters_do_not_collide_with_the_reference_ones() {
        // Les lettres du lecteur (posées par sa crate) : h p t g i d o x j.
        let taken = ["h", "p", "t", "g", "i", "d", "o", "x", "j"];
        let mut keys: Vec<&str> = build()
            .iter()
            .map(|action| action.key)
            .chain(colors().map(|action| action.key))
            .collect();
        assert!(keys.iter().all(|key| !taken.contains(key)));
        let count = keys.len();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), count);
    }
}
