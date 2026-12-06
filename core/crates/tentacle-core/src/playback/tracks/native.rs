//! LES PISTES DU LECTEUR NATIF (mpv) : relier une piste de Jellyfin à celle que le lecteur
//! voit dans le fichier, et dire comment un choix s'applique — sans renégocier le flux quand
//! le fichier se lit tel quel.
//!
//! Portage de `apps/web/src/components/player/mpvTrackMapping.ts` (`langMatch`,
//! `nativeSubFormat`, `nativeSubUrl`, `findMpvTrack`) et des décisions de
//! `apps/web/src/hooks/useMpvTrackSync.ts` (changement de piste audio, de sous-titre).
//!
//! ⚠️ Un `set aid` / `set sid` inutile fait jeter à mpv tout son cache (mpv#8422) : la règle
//! ne rend une piste native que si elle est SÛRE, et `null` quand l'appelant doit passer par
//! un fichier à part.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::offline::rules::local_playback::LANGUAGE_CODE_GROUPS;

/// Les sous-titres IMAGE (`BURN_IN_SUBTITLE_CODECS`) : Jellyfin ne sait pas les rendre en
/// texte — le lecteur natif les lit dans le fichier, sinon le serveur les incruste.
const BITMAP_CODECS: [&str; 5] = ["pgssub", "dvdsub", "dvbsub", "hdmv_pgs_subtitle", "pgs"];

/// Une piste de Jellyfin (audio ou sous-titre), telle que le titre à lire la décrit.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "PlaybackSourceTrack")]
pub struct SourceTrack {
    /// L'index du flux chez Jellyfin.
    pub index: f64,
    #[serde(default)]
    pub lang: Option<String>,
    /// Un fichier à part chez Jellyfin : jamais dans la liste du lecteur.
    #[serde(default)]
    pub external: bool,
    #[serde(default)]
    pub codec: Option<String>,
}

/// Une piste INTERNE au fichier, telle que le lecteur natif la liste (`track-list` de mpv).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "PlaybackNativeTrack")]
pub struct NativeTrack {
    /// L'identifiant du lecteur (`aid` / `sid`).
    pub id: String,
    #[serde(default)]
    pub lang: Option<String>,
}

/// Comment un choix de piste AUDIO s'applique.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export, rename = "PlaybackAudioSwitch")]
pub enum AudioSwitch {
    /// Le lecteur change de piste lui-même (lecture directe) : rien ne se renégocie.
    Native { id: String },
    /// Le flux se renégocie avec cette piste (transcodage : il n'en porte qu'une).
    Renegotiate,
}

/// Le format demandé à Jellyfin pour un sous-titre texte lu par le lecteur natif.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "PlaybackNativeSubFormat")]
pub enum NativeSubFormat {
    /// Mise en forme complète (ASS, SSA).
    Ass,
    Srt,
}

impl NativeSubFormat {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ass => "ass",
            Self::Srt => "srt",
        }
    }
}

/// Comment un choix de SOUS-TITRE s'applique.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export, rename = "PlaybackSubtitleSwitch")]
pub enum SubtitleSwitch {
    Off,
    /// Une piste du fichier, par l'identifiant du lecteur.
    Native {
        id: String,
    },
    /// Un fichier à part, au format que le lecteur rend.
    External {
        index: f64,
        format: NativeSubFormat,
    },
    /// Un sous-titre image sur un flux transcodé : le serveur l'incruste (le flux se renégocie).
    BurnIn {
        index: f64,
    },
    /// Rien à faire maintenant (la liste du lecteur n'est pas encore connue, ou la piste est
    /// une image que le lecteur lit de toute façon dans le fichier).
    Wait,
}

/// Le code canonique de la langue PRIMAIRE : la région ou l'écriture d'une étiquette IETF tombent
/// (« fr-CA », « fr-FR » → « fra »). mpv lit la langue étendue des MKV (`LanguageIETF`), Jellyfin
/// n'en donne que le code ISO 639 (« fra ») : sans ce découpage, une piste « fr-FR » ne répondait à
/// aucune piste française de Jellyfin, et la piste choisie (VFF, forcés) se reliait à sa voisine
/// (VFQ, complets) — retours du 06/12.
fn canonical(code: &str) -> String {
    let primary = code.split(['-', '_']).next().unwrap_or(code).to_lowercase();
    LANGUAGE_CODE_GROUPS
        .iter()
        .find(|group| group.contains(&primary.as_str()))
        .and_then(|group| group.last())
        .map_or(primary, |canonical| (*canonical).to_owned())
}

/// `langMatch` : deux codes de la même langue, toutes variantes ISO 639 confondues, région comprise.
pub fn lang_match(a: Option<&str>, b: Option<&str>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) if !a.is_empty() && !b.is_empty() => a == b || canonical(a) == canonical(b),
        _ => false,
    }
}

/// `nativeSubFormat` : le format demandé à Jellyfin pour un sous-titre texte.
pub fn native_sub_format(codec: Option<&str>) -> NativeSubFormat {
    match codec.map(str::to_lowercase).as_deref() {
        Some("ass" | "ssa") => NativeSubFormat::Ass,
        _ => NativeSubFormat::Srt,
    }
}

/// `nativeSubUrl` : l'adresse WebVTT d'un sous-titre, au format que le lecteur rend.
pub fn native_sub_url(url: &str, codec: Option<&str>) -> String {
    url.replacen(
        "Stream.vtt",
        &format!("Stream.{}", native_sub_format(codec).as_str()),
        1,
    )
}

pub fn is_bitmap_subtitle(codec: Option<&str>) -> bool {
    codec.is_some_and(|codec| BITMAP_CODECS.contains(&codec.to_lowercase().as_str()))
}

/// `findMpvTrack` : la piste du lecteur qui répond à une piste de Jellyfin — par la langue
/// (et son rang parmi les pistes de même langue), sinon par le rang. Les pistes EXTERNES au
/// conteneur sont écartées d'abord : elles ne sont pas dans la liste du lecteur.
pub fn find_native_track(index: f64, source: &[SourceTrack], native: &[NativeTrack]) -> Option<String> {
    let internal: Vec<&SourceTrack> = source.iter().filter(|track| !track.external).collect();
    let position = internal.iter().position(|track| track.index == index)?;
    let lang = internal[position].lang.as_deref().filter(|lang| !lang.is_empty());
    if lang.is_some() {
        let same_before = internal[..position]
            .iter()
            .filter(|track| lang_match(track.lang.as_deref(), lang))
            .count();
        let matches: Vec<&NativeTrack> = native
            .iter()
            .filter(|track| lang_match(track.lang.as_deref(), lang))
            .collect();
        if let Some(found) = matches.get(same_before).or(matches.first()) {
            return Some(found.id.clone());
        }
    }
    native.get(position).map(|track| track.id.clone())
}

/// Un changement de piste audio (`handleAudioChange`). Lecture directe : la piste du lecteur
/// (langue, puis rang, puis le rang seul tant que sa liste n'est pas connue).
pub fn audio_switch(direct_play: bool, index: f64, source: &[SourceTrack], native: &[NativeTrack]) -> AudioSwitch {
    if !direct_play {
        return AudioSwitch::Renegotiate;
    }
    let position = source.iter().position(|track| track.index == index);
    let found = if native.is_empty() {
        None
    } else {
        find_native_track(index, source, native)
            .or_else(|| position.and_then(|at| native.get(at)).map(|track| track.id.clone()))
    };
    match found.or_else(|| position.map(|at| (at + 1).to_string())) {
        Some(id) => AudioSwitch::Native { id },
        None => AudioSwitch::Renegotiate,
    }
}

/// Un choix de sous-titre (`handleSubtitleChange`, et l'application de la préférence à
/// l'ouverture). `listed` : le lecteur a donné sa liste de pistes — avant, « aucune piste »
/// veut dire « pas encore interrogé », jamais « à charger à part ».
pub fn subtitle_switch(
    direct_play: bool,
    index: Option<f64>,
    source: &[SourceTrack],
    native: &[NativeTrack],
    listed: bool,
) -> SubtitleSwitch {
    let Some(index) = index else {
        return SubtitleSwitch::Off;
    };
    let Some(track) = source.iter().find(|track| track.index == index) else {
        return SubtitleSwitch::Wait;
    };
    let bitmap = is_bitmap_subtitle(track.codec.as_deref());
    let external = SubtitleSwitch::External {
        index,
        format: native_sub_format(track.codec.as_deref()),
    };
    if !direct_play {
        // Les sous-titres WebVTT d'un manifeste HLS ne sont pas rendus par mpv : toujours le
        // fichier à part, au format natif ; une image s'incruste côté serveur.
        return if bitmap {
            SubtitleSwitch::BurnIn { index }
        } else {
            external
        };
    }
    if let Some(id) = find_native_track(index, source, native) {
        return SubtitleSwitch::Native { id };
    }
    if !listed || bitmap {
        SubtitleSwitch::Wait
    } else {
        external
    }
}

/// Les pistes posées À L'OUVERTURE du fichier — par le RANG, la liste du lecteur n'étant pas
/// encore connue : poser la bonne piste d'emblée évite un changement après la première image
/// (qui vide le cache). La liste connue, `audio_switch` et `subtitle_switch` font foi.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export, rename = "PlaybackNativeOpenTracks")]
pub struct NativeOpenTracks {
    /// L'`aid` du lecteur ; `null` : sa piste par défaut.
    pub audio: Option<String>,
    pub subtitle: SubtitleSwitch,
}

/// Le rang (à partir de 1) d'une piste parmi les pistes INTERNES : son identifiant chez mpv.
fn internal_rank(index: f64, source: &[SourceTrack]) -> Option<String> {
    source
        .iter()
        .filter(|track| !track.external)
        .position(|track| track.index == index)
        .map(|at| (at + 1).to_string())
}

pub fn open_tracks(
    direct_play: bool,
    audio_index: Option<f64>,
    subtitle_index: Option<f64>,
    audio: &[SourceTrack],
    subtitles: &[SourceTrack],
) -> NativeOpenTracks {
    // Un flux transcodé ne porte QUE la piste demandée : `aid=1`, quoi que le fichier d'avant ait posé.
    let audio = if direct_play {
        audio_index.and_then(|index| internal_rank(index, audio))
    } else {
        Some("1".to_owned())
    };
    let subtitle = match subtitle_index {
        Some(index) if direct_play => match internal_rank(index, subtitles) {
            Some(id) => SubtitleSwitch::Native { id },
            None => subtitle_switch(true, Some(index), subtitles, &[], true),
        },
        index => subtitle_switch(false, index, subtitles, &[], true),
    };
    NativeOpenTracks { audio, subtitle }
}
