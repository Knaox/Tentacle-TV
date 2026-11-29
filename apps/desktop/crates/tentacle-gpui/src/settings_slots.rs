//! Les lignes de Réglages dont le contrôle vit dans une zone que la page des réglages (`comptes`) ne
//! peut pas importer : l'assemblage les fournit par `settings_slot` (besoin de `comptes`, 23/11).
//!
//! « Décodage matériel » (`HardwareDecodingSelect.tsx`) : le segmenté Auto · Copie mémoire · Logiciel à
//! droite (`hardwareDecoding.trailing`), et sous la phrase la note du choix, puis ce qui a RÉELLEMENT
//! décodé à la dernière lecture (`hardwareDecoding`). Pris à la lecture suivante, sans relance.
use gpui::{App, IntoElement, ParentElement, Styled, Window, div, px};
use tentacle_gpui_kit::components::Segmented;
use tentacle_gpui_kit::{i18n, settings_slot, theme};
use tentacle_gpui_player::hardware_decoding::{
    HardwareDecoding, decoder_is_software, hwdec_choice, last_active_decoder, set_hwdec_choice,
};

fn key_of(choice: HardwareDecoding) -> &'static str {
    match choice {
        HardwareDecoding::Auto => "auto",
        HardwareDecoding::Copy => "copy",
        HardwareDecoding::Off => "off",
    }
}

fn choice_of(key: &str) -> HardwareDecoding {
    match key {
        "copy" => HardwareDecoding::Copy,
        "off" => HardwareDecoding::Off,
        _ => HardwareDecoding::Auto,
    }
}

pub fn install(cx: &mut App) {
    settings_slot::provide(cx, "hardwareDecoding.trailing", |_: &mut Window, cx: &mut App| {
        Some(
            Segmented::new("settings.hardwareDecoding")
                .option("auto", i18n::tr("preferences:hwDecodeAuto"))
                .option("copy", i18n::tr("preferences:hwDecodeCopy"))
                .option("off", i18n::tr("preferences:hwDecodeOff"))
                .selected(key_of(hwdec_choice(cx)))
                .on_select(|key, window, cx| {
                    set_hwdec_choice(choice_of(key), cx);
                    window.refresh();
                })
                .into_any_element(),
        )
    });
    settings_slot::provide(cx, "hardwareDecoding", |_: &mut Window, cx: &mut App| {
        let p = theme::palette();
        let hint = match hwdec_choice(cx) {
            HardwareDecoding::Auto => "preferences:hwDecodeAutoHint",
            HardwareDecoding::Copy => "preferences:hwDecodeCopyHint",
            HardwareDecoding::Off => "preferences:hwDecodeOffHint",
        };
        // Rien tant qu'aucune lecture n'a eu lieu sur cet appareil.
        let active = last_active_decoder(cx).map(|decoder| {
            if decoder_is_software(Some(decoder.as_str())) {
                i18n::tr("preferences:hwDecodeActiveSoftware")
            } else {
                i18n::tr_with("preferences:hwDecodeActiveHardware", &[("decoder", decoder)])
            }
        });
        Some(
            div()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .text_size(px(13.0))
                .text_color(p.text_tertiary)
                .child(i18n::tr(hint))
                .children(active)
                .into_any_element(),
        )
    });
}
