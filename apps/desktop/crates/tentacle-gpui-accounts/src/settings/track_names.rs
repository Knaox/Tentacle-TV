//! Les NOMS de « Pistes par bibliothèque » (`languageOptions.ts`, `SettingsLanguages.tsx`) : les
//! langues proposées et leur clé de texte, les modes de sous-titres, les bibliothèques de vidéos
//! du compte.
use tentacle_client::{Client, LibraryAnswer, LibraryEntry, LibraryIntent, RemoteDataAnswer, RemoteDataIntent};
use tentacle_gpui_kit::engine::Refused;
use tentacle_gpui_kit::{i18n, t};

pub(super) const CODES: [&str; 38] = [
    "fre", "fre-vff", "fre-vfq", "eng", "jpn", "ger", "spa", "ita", "por", "rus", "kor", "chi", "ara", "pol", "dut",
    "cze", "hin", "tha", "swe", "nor", "fin", "tur", "hun", "rum", "gre", "dan", "heb", "vie", "ind", "may", "ukr",
    "bul", "hrv", "srp", "cat", "tam", "tel", "per",
];
const KEYS: [&str; 38] = [
    "Fr", "FrVff", "FrVfq", "En", "Ja", "De", "Es", "It", "Pt", "Ru", "Ko", "Zh", "Ar", "Pl", "Nl", "Cs", "Hi", "Th",
    "Sv", "No", "Fi", "Tr", "Hu", "Ro", "El", "Da", "He", "Vi", "Id", "Ms", "Uk", "Bg", "Hr", "Sr", "Ca", "Ta", "Te",
    "Fa",
];
pub(super) const MODES: [(&str, &str); 4] = [
    ("none", "modeDisabled"),
    ("always", "modeAlwaysOn"),
    ("forced", "modeForcedOnly"),
    ("signs", "modeSignsSongs"),
];

pub(super) fn language(code: &str) -> String {
    if code == "original" {
        return t!("preferences:langOriginal");
    }
    CODES.iter().position(|known| *known == code).map_or_else(
        || code.to_owned(),
        |index| i18n::tr(&format!("preferences:lang{}", KEYS[index])),
    )
}

/// Les bibliothèques du compte, sans la musique (D-15) : aussi les cibles des règles « avant la fin ».
pub(super) async fn read_libraries(client: Client) -> Result<Vec<(String, String)>, Refused> {
    match client
        .ask(LibraryIntent::RemoteData(RemoteDataIntent::Libraries {}))
        .await?
    {
        LibraryAnswer::RemoteData(RemoteDataAnswer::Libraries(entries)) => Ok(entries
            .into_iter()
            // D-15 : rien de musical dans Tentacle (ni musique, ni playlists) ; le reste comme la référence.
            .filter(|entry: &LibraryEntry| {
                !matches!(entry.view.collection_type.as_deref(), Some("music" | "playlists"))
            })
            .map(|entry| (entry.view.id, entry.view.name))
            .collect()),
        _ => Err(Refused::internal()),
    }
}
