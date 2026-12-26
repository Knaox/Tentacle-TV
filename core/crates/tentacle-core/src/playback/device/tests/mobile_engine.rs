//! Le lecteur choisi sur un téléphone, contre la règle qu'employait le mobile. Les cas ont été écrits par le
//! TypeScript du mobile (`engineRouter.ts`) le jour du portage ; ils restent la preuve une fois lui retiré.

use serde::Deserialize;
use serde_json::{Value, json};

use super::*;
use crate::parity;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Input {
    platform: String,
    setting: MobileEngineSetting,
    mpv_available: bool,
    air_play_active: bool,
    prefer_system_atmos: bool,
    styled_subtitles_via_mpv: bool,
    av1_hardware: bool,
    #[serde(default)]
    container: Option<String>,
    streams: Vec<Value>,
    selected_audio_index: f64,
    selected_subtitle_index: f64,
}

#[test]
fn matches_the_choice_the_mobile_made() {
    let cases = parity::load::<Input, Value>("playback/device.mobileEngine.cases.json");
    assert!(cases.len() >= 400, "le jeu de cas communs est trop mince");
    for case in cases {
        let input = &case.input;
        let known = |index: f64| (index >= 0.0).then_some(index);
        let ios = input.platform == "ios";
        let container = input.container.as_deref();
        let mpv = mobile_plays_with_mpv(&MobileEngineInput {
            ios,
            settings: MobileEngineSettings {
                setting: input.setting,
                prefer_system_atmos: input.prefer_system_atmos,
                styled_subtitles_via_mpv: input.styled_subtitles_via_mpv,
            },
            mpv_available: input.mpv_available,
            air_play: input.air_play_active,
            av1_hardware: input.av1_hardware,
            container,
            streams: &input.streams,
            audio: known(input.selected_audio_index),
            subtitle: known(input.selected_subtitle_index),
        });
        let told = json!({ "mpv": mpv, "plausible": native_media_plausible(ios, container, &input.streams) });
        parity::assert_same_json(&told, &case.expected, &case.name);
    }
}
