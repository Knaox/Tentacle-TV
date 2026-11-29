//! Ce que la boîte d'import comprend de ce qui est COLLÉ, avant l'envoi — `api-client/music/import/importEntry.ts`
//! (`classifyPasted`, `arrivingShareLink`) : un lien reconnu (sa source, playlist ou album, lisible ou non), un
//! lien inconnu, une liste de titres, ou rien.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::links::{recognize_import_url, recognize_tentacle_share};

/// Les sources que le cœur lit lui-même (`CORE_IMPORT_SOURCES`).
pub const CORE_IMPORT_SOURCES: [&str; 3] = ["spotify", "apple", "deezer"];

/// Le cœur lit-il cette source ? Un lien de partage d'un autre Tentacle, si le serveur le sait (`coreReadsImport`).
pub fn core_reads_import(source: &str, tentacle_share: bool) -> bool {
    CORE_IMPORT_SOURCES.contains(&source) || (source == "tentacle" && tentacle_share)
}

/// Ce que l'utilisateur envoie : un lien, ou un texte (`ImportUserInput`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[ts(export, export_to = "octave/")]
pub enum ImportUserInput {
    Url { url: String },
    Text { text: String },
}

/// Ce qui est collé (`PastedImport`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export, export_to = "octave/")]
pub enum PastedImport {
    Empty,
    Url {
        source: String,
        album: bool,
        readable: bool,
        input: ImportUserInput,
    },
    UnknownUrl,
    Text {
        lines: usize,
        input: ImportUserInput,
    },
}

/// Un lien seul sur sa ligne (`/^(?:https?:\/\/|spotify:)\S+$/i`).
fn is_link(text: &str) -> bool {
    let lower = text.chars().take(8).collect::<String>().to_ascii_lowercase();
    let head = ["https://", "http://", "spotify:"]
        .iter()
        .find(|prefix| lower.starts_with(**prefix))
        .map(|prefix| prefix.len());
    head.is_some_and(|head| text.len() > head) && !text.chars().any(char::is_whitespace)
}

/// `extension_sources` : ce que l'extension du compte lit en plus du cœur (YouTube…) ; `tentacle_share` : le
/// serveur lit un lien de partage d'un autre Tentacle (`music.playlistShare`).
pub fn classify_pasted(raw: &str, extension_sources: &[String], tentacle_share: bool) -> PastedImport {
    let text = raw.trim();
    if text.is_empty() {
        return PastedImport::Empty;
    }
    if !text.contains('\n') && is_link(text) {
        let Some(url) = recognize_import_url(text) else {
            return PastedImport::UnknownUrl;
        };
        let readable = core_reads_import(&url.source, tentacle_share)
            || (url.source != "tentacle" && extension_sources.contains(&url.source));
        return PastedImport::Url {
            album: url.kind == "album",
            readable,
            source: url.source,
            input: ImportUserInput::Url { url: text.to_owned() },
        };
    }
    let lines = text.lines().filter(|line| !line.trim().is_empty()).count();
    PastedImport::Text {
        lines,
        input: ImportUserInput::Text { text: text.to_owned() },
    }
}

/// L'arrivée par la page d'un lien (`/octave/import?share=…`) : le lien à coller dans la boîte, ou rien — lien
/// non reconnu, ou pas le droit d'importer (rien ne s'ouvre).
pub fn arriving_share_link(raw: Option<&str>, allowed: bool) -> Option<String> {
    if !allowed {
        return None;
    }
    recognize_tentacle_share(raw.filter(|raw| !raw.is_empty())?).map(|found| found.url)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_pasted() {
        let none: Vec<String> = Vec::new();
        assert_eq!(classify_pasted("   ", &none, false), PastedImport::Empty);
        assert_eq!(
            classify_pasted("https://evil.example/x", &none, false),
            PastedImport::UnknownUrl
        );
        let spotify = classify_pasted(" https://open.spotify.com/album/4aawyAB9vmqN3uQ7FjRGTy ", &none, false);
        assert!(
            matches!(spotify, PastedImport::Url { ref source, album: true, readable: true, .. } if source == "spotify")
        );
        // YouTube : lisible par l'extension seulement.
        let youtube = "https://music.youtube.com/playlist?list=PLx0sYbCqOb8TBPRdmBHs5Iftvv9TPboYG";
        assert!(matches!(
            classify_pasted(youtube, &none, false),
            PastedImport::Url { readable: false, .. }
        ));
        assert!(matches!(
            classify_pasted(youtube, &["youtube".into()], false),
            PastedImport::Url { readable: true, .. }
        ));
        // Un partage Tentacle : seulement si le serveur le lit ; jamais par l'extension.
        let share = "https://tv.example/octave/share/AbCdEfGhIjKlMnOpQrStUv";
        assert!(matches!(
            classify_pasted(share, &["tentacle".into()], false),
            PastedImport::Url { readable: false, .. }
        ));
        assert!(matches!(
            classify_pasted(share, &none, true),
            PastedImport::Url { readable: true, .. }
        ));
        // Une liste : les lignes non vides.
        let text = classify_pasted("Artiste - Titre\n\n  \nAutre - Chanson\r\n", &none, false);
        assert!(matches!(text, PastedImport::Text { lines: 2, .. }));
    }

    #[test]
    fn a_share_link_arrives_only_when_allowed() {
        let share = "https://tv.example/octave/share/AbCdEfGhIjKlMnOpQrStUv";
        assert_eq!(arriving_share_link(Some(share), true).as_deref(), Some(share));
        assert_eq!(arriving_share_link(Some(share), false), None);
        assert_eq!(arriving_share_link(Some("https://evil.example/"), true), None);
        assert_eq!(arriving_share_link(None, true), None);
    }
}
