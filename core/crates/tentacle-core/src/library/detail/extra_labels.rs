//! LE NOM d'un extra LOCAL — portage de `packages/shared/src/extras/extraLabels.ts` : son genre
//! (`ExtraType`, sinon `Type` : une bande-annonce reste `Trailer`) et son titre. Depuis Jellyfin 12, un
//! extra sans titre à lui porte le nom de son GENRE en anglais (« Trailer », « Behind The Scenes »,
//! « Trailer 2 ») ; avant, celui de son fichier, suffixe compris (« The Matrix (1999)-trailer »). Ces
//! noms-là se traduisent (l'écran les écrit par les clés `common:extraKind…`) ; un vrai titre reste tel
//! quel.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "LibraryExtraKind")]
pub enum ExtraKind {
    Trailer,
    Teaser,
    BehindTheScenes,
    DeletedScene,
    Featurette,
    Interview,
    Scene,
    Short,
    Clip,
    Sample,
    ThemeSong,
    ThemeVideo,
    Bloopers,
    Extra,
}

impl ExtraKind {
    /// `LABEL_KEYS` : la clé de texte du genre.
    pub fn label_key(self) -> &'static str {
        match self {
            Self::Trailer => "common:extraKindTrailer",
            Self::Teaser => "common:extraKindTeaser",
            Self::BehindTheScenes => "common:extraKindBehindTheScenes",
            Self::DeletedScene => "common:extraKindDeletedScene",
            Self::Featurette => "common:extraKindFeaturette",
            Self::Interview => "common:extraKindInterview",
            Self::Scene => "common:extraKindScene",
            Self::Short => "common:extraKindShort",
            Self::Clip => "common:extraKindClip",
            Self::Sample => "common:extraKindSample",
            Self::ThemeSong => "common:extraKindThemeSong",
            Self::ThemeVideo => "common:extraKindThemeVideo",
            Self::Bloopers => "common:extraKindBloopers",
            Self::Extra => "common:extraKindExtra",
        }
    }
}

/// Le titre d'un extra : son genre (à traduire), son genre numéroté (`common:extraNumbered`), ou un
/// vrai titre.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export, rename = "LibraryExtraTitle")]
pub enum ExtraTitle {
    Kind { kind: ExtraKind },
    Numbered { kind: ExtraKind, number: String },
    Text { text: String },
}

/// Ce que la rangée « Extras » dit d'un extra local : son titre, et son genre (le sous-titre, tu quand
/// il redit le titre).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "LibraryFicheExtra")]
pub struct FicheExtra {
    pub title: ExtraTitle,
    pub kind: ExtraKind,
}

/// `fold` puis `SPELLINGS` : le genre nommé par `raw`.
fn known_kind(raw: &str) -> Option<ExtraKind> {
    let folded: String = raw
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '_' && *c != '-')
        .collect::<String>()
        .to_lowercase();
    Some(match folded.as_str() {
        "trailer" | "trailers" => ExtraKind::Trailer,
        "teaser" | "teasers" => ExtraKind::Teaser,
        "behindthescenes" => ExtraKind::BehindTheScenes,
        "deleted" | "deletedscene" | "deletedscenes" => ExtraKind::DeletedScene,
        "featurette" | "featurettes" => ExtraKind::Featurette,
        "interview" | "interviews" => ExtraKind::Interview,
        "scene" | "scenes" => ExtraKind::Scene,
        "short" | "shorts" => ExtraKind::Short,
        "clip" | "clips" => ExtraKind::Clip,
        "sample" | "samples" => ExtraKind::Sample,
        "themesong" => ExtraKind::ThemeSong,
        "themevideo" => ExtraKind::ThemeVideo,
        "blooper" | "bloopers" => ExtraKind::Bloopers,
        "extra" | "extras" => ExtraKind::Extra,
        _ => return None,
    })
}

/// `localExtraKind`.
pub fn local_extra_kind(extra_type: Option<&str>, item_type: Option<&str>) -> ExtraKind {
    extra_type
        .and_then(known_kind)
        .unwrap_or(if item_type == Some("Trailer") {
            ExtraKind::Trailer
        } else {
            ExtraKind::Extra
        })
}

/// `splitGenericName` : « Trailer 2 » → (« Trailer », « 2 »).
fn split_generic(name: &str) -> (&str, Option<&str>) {
    let digits = name.trim_end_matches(|c: char| c.is_ascii_digit());
    let spaces = digits.trim_end();
    if digits.len() < name.len() && spaces.len() < digits.len() && !spaces.is_empty() {
        return (spaces, Some(&name[digits.len()..]));
    }
    (name, None)
}

/// `FILE_SUFFIX` : (le reste, sans le suffixe) si le nom finit par `-trailer`, `.teaser`, `_extra`…
fn file_suffix(name: &str) -> Option<&str> {
    const SUFFIXES: [&str; 13] = [
        "trailer",
        "teaser",
        "behindthescenes",
        "deleted",
        "deletedscene",
        "featurette",
        "interview",
        "scene",
        "short",
        "clip",
        "sample",
        "other",
        "extra",
    ];
    let lower = name.to_lowercase();
    SUFFIXES.iter().find_map(|suffix| {
        let cut = lower.len().checked_sub(suffix.len() + 1)?;
        let separator = lower.as_bytes().get(cut)?;
        (lower.ends_with(suffix) && matches!(separator, b'-' | b'.' | b'_') && name.is_char_boundary(cut))
            .then(|| &name[..cut])
    })
}

/// `OWNER_FILE_NAME` : ce qui reste est le nom du film, année comprise (« … (1999) »).
fn owner_file_name(rest: &str) -> bool {
    let bytes = rest.as_bytes();
    bytes.len() >= 6
        && bytes[bytes.len() - 1] == b')'
        && bytes[bytes.len() - 6] == b'('
        && bytes[bytes.len() - 5..bytes.len() - 1].iter().all(u8::is_ascii_digit)
}

/// `localExtraTitle` et le genre d'un extra local.
pub fn fiche_extra(name: Option<&str>, extra_type: Option<&str>, item_type: Option<&str>) -> FicheExtra {
    let kind = local_extra_kind(extra_type, item_type);
    let name = name.map(str::trim).unwrap_or("");
    let title = if name.is_empty() {
        ExtraTitle::Kind { kind }
    } else {
        let (generic, number) = split_generic(name);
        match (known_kind(generic), number) {
            (Some(own), Some(number)) => ExtraTitle::Numbered {
                kind: own,
                number: number.to_owned(),
            },
            (Some(own), None) => ExtraTitle::Kind { kind: own },
            (None, _) => match file_suffix(name).map(str::trim) {
                None => ExtraTitle::Text { text: name.to_owned() },
                Some(rest) if rest.is_empty() || owner_file_name(rest) => ExtraTitle::Kind { kind },
                Some(rest) => ExtraTitle::Text { text: rest.to_owned() },
            },
        }
    };
    FicheExtra { title, kind }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_nom_de_genre_se_traduit_numerote_ou_non() {
        let trailer = fiche_extra(Some("Trailer"), Some("Trailer"), None);
        assert_eq!(
            trailer.title,
            ExtraTitle::Kind {
                kind: ExtraKind::Trailer
            }
        );
        let second = fiche_extra(Some("Behind The Scenes 2"), Some("BehindTheScenes"), None);
        assert_eq!(
            second.title,
            ExtraTitle::Numbered {
                kind: ExtraKind::BehindTheScenes,
                number: "2".into()
            }
        );
        assert_eq!(fiche_extra(None, None, Some("Trailer")).kind, ExtraKind::Trailer);
    }

    #[test]
    fn un_nom_de_fichier_suffixe_garde_son_titre_ou_prend_son_genre() {
        let owner = fiche_extra(Some("The Matrix (1999)-trailer"), Some("Trailer"), None);
        assert_eq!(
            owner.title,
            ExtraTitle::Kind {
                kind: ExtraKind::Trailer
            }
        );
        let own = fiche_extra(Some("Dream Architecture-featurette"), Some("Featurette"), None);
        assert_eq!(
            own.title,
            ExtraTitle::Text {
                text: "Dream Architecture".into()
            }
        );
        let plain = fiche_extra(Some("Making Of"), Some("BehindTheScenes"), None);
        assert_eq!(
            plain.title,
            ExtraTitle::Text {
                text: "Making Of".into()
            }
        );
    }
}
