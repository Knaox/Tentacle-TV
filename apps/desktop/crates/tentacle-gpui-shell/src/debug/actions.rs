//! Les ACTIONS que la coquille met elle-même au menu de débogage (les zones ajoutent les leurs par
//! `kit::debug::add_action` : le lecteur ses bascules de mpv et ses pannes simulées, le verre la
//! sienne). Celles de la référence qui n'ont pas encore leur pièce ici le DISENT (raison au lieu
//! de la phrase) plutôt que de manquer (`reserved.rs`). « Thème clair » et « Langue » n'y sont plus :
//! la référence ne les a pas, et leurs touches (t, l) sont celles du tone-mapping et du verre.
use tentacle_gpui_kit::debug::{self, DebugAction, DebugGroup, DebugStatus};
use tentacle_gpui_kit::glass::setting;

pub fn install(cx: &mut gpui::App) {
    debug::add_action(
        cx,
        DebugAction::button("update", DebugGroup::App, "Pop-up de mise à jour", "u")
            .hint("Montre le vrai écran des mises à jour, dans l'état choisi. Rien n'est téléchargé ni installé.")
            .choices(crate::update_ui::demo::CHOICES)
            .status(|cx| DebugStatus::on(crate::update_ui::demo::active(cx)))
            .run(|choice, _, cx| crate::update_ui::demo::show(choice, cx)),
    );
    super::reserved::install(cx, DebugGroup::App);
    super::reserved::install(cx, DebugGroup::Display);
    debug::add_action(
        cx,
        DebugAction::switch("liquid-glass", DebugGroup::Display, "Liquid Glass (Tentacle)", "l")
            .hint("Le réglage de Réglages › Apparence, basculé d'ici — utile en pleine lecture, où les réglages sont hors d'atteinte.")
            .status(|cx| {
                if setting::capable() {
                    DebugStatus::on(setting::setting_on(cx))
                } else {
                    DebugStatus::unavailable("verre natif absent (macOS 26 seulement)")
                }
            })
            .run(|_, _, cx| {
                if !setting::capable() {
                    return "verre natif absent de cette app".to_owned();
                }
                let next = !setting::setting_on(cx);
                setting::set_setting(next, cx);
                format!("Liquid Glass {} (réglage de l'appareil)", if next { "allumé" } else { "coupé" })
            }),
    );
    debug::add_action(
        cx,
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
    );
    super::reserved::install(cx, DebugGroup::Player);
}
