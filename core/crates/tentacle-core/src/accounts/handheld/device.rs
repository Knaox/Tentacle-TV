//! LES RÉGLAGES DE CET APPAREIL — ceux d'une app de poche : le thème, le verre, l'ouverture, la langue, le lecteur, les
//! avis d'un transfert. Ils suivent l'appareil, pas le compte.
//!
//! ⚠️ Mêmes clés, mêmes textes et mêmes défauts que l'app 1.40.1 (`engineSettings.ts`, `themeMode.ts`, `liquidGlass.ts`,
//! `bootIntroSettings.ts`, `deviceSettings.ts`) : une mise à jour ne perd aucun choix, et le code qui s'ouvre AVANT le
//! moteur (le thème, l'ouverture) les relit tels quels. Au défaut, la clé se retire, sauf là où 1.40.1 l'écrivait.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::context::CoreContext;
use crate::door::Refusal;

pub const LANGUAGE_KEY: &str = "tentacle_language";
const THEME_KEY: &str = "tentacle_theme_mode";
const GLASS_KEY: &str = "tentacle_liquid_glass";
const INTRO_KEY: &str = "tentacle_boot_intro";
const SOUND_KEY: &str = "tentacle_boot_sound";
const PLAYER_KEY: &str = "tentacle_video_engine";
const ATMOS_KEY: &str = "tentacle_prefer_system_atmos";
const STYLED_KEY: &str = "tentacle_mpv_styled_subs";
const SCALE_KEY: &str = "tentacle_sub_scale";
const POSITION_KEY: &str = "tentacle_sub_pos";
const RATE_KEY: &str = "tentacle_match_frame_rate";
const READY_KEY: &str = "tentacle_offline_notify_ready";
const LIVE_KEY: &str = "tentacle_offline_live_activity";

/// La taille des sous-titres : de la moitié au double ; 160 % d'office sur un téléphone (décision du 20/10/2026).
const SCALE: Span = Span {
    from: 0.5,
    to: 2.0,
    unset: 1.6,
};
/// Leur place, en pourcentage de la hauteur : 100 au bas de l'image.
const POSITION: Span = Span {
    from: 50.0,
    to: 100.0,
    unset: 100.0,
};

struct Span {
    from: f64,
    to: f64,
    unset: f64,
}

impl Span {
    fn read(&self, raw: Option<&str>) -> f64 {
        let number = raw.and_then(|raw| raw.trim().parse::<f64>().ok());
        number
            .filter(|number| number.is_finite())
            .map_or(self.unset, |number| number.clamp(self.from, self.to))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum DeviceTheme {
    Light,
    /// Sans choix, l'app est sombre, sur tous les appareils d'un même compte.
    #[default]
    Dark,
    Auto,
}

/// Le lecteur vidéo : celui que l'app choisit, celui du système, ou le lecteur avancé.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum DevicePlayer {
    #[default]
    Auto,
    Native,
    Mpv,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct DeviceSettings {
    pub theme: DeviceTheme,
    pub liquid_glass: bool,
    pub boot_intro: bool,
    pub boot_sound: bool,
    /// La langue choisie ici ; `null` : aucune, l'app prend celle du système.
    pub language: Option<String>,
    pub player: DevicePlayer,
    pub prefer_system_atmos: bool,
    pub styled_subtitles: bool,
    /// 1 : la taille de la piste.
    pub subtitle_scale: f64,
    /// 100 : le bas de l'image.
    pub subtitle_position: f64,
    pub match_frame_rate: bool,
    /// Prévenir quand un titre gardé est prêt.
    pub notify_ready: bool,
    /// Le suivi en direct d'un transfert.
    pub live_transfers: bool,
}

/// Un réglage, et sa nouvelle valeur.
#[derive(Clone, Debug, Serialize, Deserialize, TS)]
#[serde(tag = "setting", content = "value", rename_all = "camelCase")]
#[ts(export)]
pub enum DeviceSettingChange {
    Theme(DeviceTheme),
    LiquidGlass(bool),
    BootIntro(bool),
    BootSound(bool),
    Language(String),
    Player(DevicePlayer),
    PreferSystemAtmos(bool),
    StyledSubtitles(bool),
    SubtitleScale(f64),
    SubtitlePosition(f64),
    MatchFrameRate(bool),
    NotifyReady(bool),
    LiveTransfers(bool),
}

/// Allumé d'office : seul « 0 » coupe.
fn on_unless_zero(raw: Option<&str>) -> bool {
    raw != Some("0")
}

fn zero_when_off(on: bool) -> Option<String> {
    (!on).then(|| "0".to_owned())
}

/// Où s'écrit un changement, et sous quel texte ; `None` : la clé se retire. PUR.
fn written(change: &DeviceSettingChange) -> (&'static str, Option<String>) {
    use DeviceSettingChange as C;
    let text = |text: &str| Some(text.to_owned());
    match change {
        C::Theme(theme) => (
            THEME_KEY,
            text(match theme {
                DeviceTheme::Light => "light",
                DeviceTheme::Dark => "dark",
                DeviceTheme::Auto => "auto",
            }),
        ),
        C::LiquidGlass(on) => (GLASS_KEY, Some(on.to_string())),
        C::BootIntro(on) => (INTRO_KEY, zero_when_off(*on)),
        C::BootSound(on) => (SOUND_KEY, zero_when_off(*on)),
        C::Language(language) => (LANGUAGE_KEY, text(language)),
        C::Player(player) => (
            PLAYER_KEY,
            match player {
                DevicePlayer::Auto => None,
                DevicePlayer::Native => text("native"),
                DevicePlayer::Mpv => text("mpv"),
            },
        ),
        C::PreferSystemAtmos(on) => (ATMOS_KEY, on.then(|| "1".to_owned())),
        C::StyledSubtitles(on) => (STYLED_KEY, zero_when_off(*on)),
        // Au dixième : un curseur rend 1,2000000000000002.
        C::SubtitleScale(scale) => (SCALE_KEY, Some(tenths(scale.clamp(SCALE.from, SCALE.to)).to_string())),
        C::SubtitlePosition(place) => (
            POSITION_KEY,
            Some(place.clamp(POSITION.from, POSITION.to).round().to_string()),
        ),
        C::MatchFrameRate(on) => (RATE_KEY, zero_when_off(*on)),
        C::NotifyReady(on) => (READY_KEY, zero_when_off(*on)),
        C::LiveTransfers(on) => (LIVE_KEY, zero_when_off(*on)),
    }
}

fn tenths(value: f64) -> f64 {
    (value * 10.0).round() / 10.0
}

pub async fn settings(context: &CoreContext) -> Result<DeviceSettings, Refusal> {
    let read = async |key: &str| {
        let kept = context.services.store.get(key).await;
        kept.map_err(|error| Refusal(error.code()))
    };
    let (theme, glass, player) = (read(THEME_KEY).await?, read(GLASS_KEY).await?, read(PLAYER_KEY).await?);
    Ok(DeviceSettings {
        theme: match theme.as_deref() {
            Some("light") => DeviceTheme::Light,
            Some("auto") => DeviceTheme::Auto,
            _ => DeviceTheme::Dark,
        },
        liquid_glass: glass.is_none_or(|glass| glass == "true"),
        boot_intro: on_unless_zero(read(INTRO_KEY).await?.as_deref()),
        boot_sound: on_unless_zero(read(SOUND_KEY).await?.as_deref()),
        language: read(LANGUAGE_KEY).await?.filter(|language| !language.is_empty()),
        player: match player.as_deref() {
            Some("native") => DevicePlayer::Native,
            Some("mpv") => DevicePlayer::Mpv,
            _ => DevicePlayer::Auto,
        },
        prefer_system_atmos: read(ATMOS_KEY).await?.as_deref() == Some("1"),
        styled_subtitles: on_unless_zero(read(STYLED_KEY).await?.as_deref()),
        subtitle_scale: SCALE.read(read(SCALE_KEY).await?.as_deref()),
        subtitle_position: POSITION.read(read(POSITION_KEY).await?.as_deref()),
        match_frame_rate: on_unless_zero(read(RATE_KEY).await?.as_deref()),
        notify_ready: on_unless_zero(read(READY_KEY).await?.as_deref()),
        live_transfers: on_unless_zero(read(LIVE_KEY).await?.as_deref()),
    })
}

pub async fn set(context: &CoreContext, change: &DeviceSettingChange) -> Result<DeviceSettings, Refusal> {
    let (key, value) = written(change);
    let store = &context.services.store;
    let kept = match value {
        Some(value) => store.set(key, &value).await,
        None => store.remove(key).await,
    };
    kept.map_err(|error| Refusal(error.code()))?;
    settings(context).await
}
