//! Le `localStorage` d'une ORIGINE, tel que Chromium (donc Electron) le range dans sa base LevelDB
//! (`Local Storage/leveldb`) : `_<origine>\0<clé>` → `<valeur>`, la clé et la valeur précédées d'un
//! octet d'encodage — `1` : Latin-1 (un octet par caractère), `0` : UTF-16 petit-boutiste.
//! Les clés `META:…` / `METAACCESS:…` (tailles, dates d'accès) et celles des AUTRES origines (une
//! iframe YouTube y range les siennes) sont laissées de côté.
//!
//! ⚠️ Les valeurs portent des jetons : rien ici ne se journalise.

use std::collections::BTreeMap;
use std::path::Path;

use super::leveldb;

/// L'origine du web d'Electron (`appProtocol.ts` : `tentacle://app`).
pub const ELECTRON_ORIGIN: &str = "tentacle://app";

/// Le dossier de la base, sous le dossier de données de Chromium.
pub fn database_dir(profile: &Path) -> std::path::PathBuf {
    profile.join("Local Storage").join("leveldb")
}

/// Les paires de l'origine ; `Err` : la base ne se lit pas (la cause seulement).
pub fn read_origin(profile: &Path, origin: &str) -> Result<BTreeMap<String, String>, leveldb::ReadError> {
    Ok(pairs_of(&leveldb::read(&database_dir(profile))?, origin))
}

/// Les paires d'une origine, dans le contenu d'une base. PUR, testé.
pub fn pairs_of(content: &BTreeMap<Vec<u8>, Vec<u8>>, origin: &str) -> BTreeMap<String, String> {
    let mut prefix = vec![b'_'];
    prefix.extend_from_slice(origin.as_bytes());
    prefix.push(0);
    content
        .iter()
        .filter_map(|(key, value)| {
            let name = decode(key.strip_prefix(prefix.as_slice())?)?;
            Some((name, decode(value)?))
        })
        .collect()
}

/// Une chaîne de Chromium : son octet d'encodage, puis le texte. Illisible : `None` (la paire est
/// laissée de côté, jamais devinée).
fn decode(bytes: &[u8]) -> Option<String> {
    let (kind, text) = bytes.split_first()?;
    match kind {
        1 => Some(text.iter().map(|byte| char::from(*byte)).collect()),
        0 if text.len() % 2 == 0 => {
            let units: Vec<u16> = text
                .as_chunks::<2>()
                .0
                .iter()
                .map(|pair| u16::from_le_bytes(*pair))
                .collect();
            String::from_utf16(&units).ok()
        }
        _ => None,
    }
}

#[cfg(test)]
pub mod testing {
    /// Une clé de l'origine, encodée comme Chromium (Latin-1 si elle tient, UTF-16 sinon).
    pub fn key(origin: &str, name: &str) -> Vec<u8> {
        let mut out = vec![b'_'];
        out.extend_from_slice(origin.as_bytes());
        out.push(0);
        out.extend(encode(name));
        out
    }

    pub fn encode(text: &str) -> Vec<u8> {
        if text.chars().all(|c| u32::from(c) < 256) {
            let mut out = vec![1];
            out.extend(text.chars().map(|c| u32::from(c) as u8));
            return out;
        }
        let mut out = vec![0];
        for unit in text.encode_utf16() {
            out.extend_from_slice(&unit.to_le_bytes());
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::testing::{encode, key};
    use super::{ELECTRON_ORIGIN, pairs_of};

    #[test]
    fn only_the_pairs_of_the_origin_both_encodings() {
        let mut content = BTreeMap::new();
        content.insert(key(ELECTRON_ORIGIN, "tentacle_language"), encode("fr"));
        content.insert(key(ELECTRON_ORIGIN, "tentacle_user"), encode("{\"Name\":\"Zoé 🐙\"}"));
        content.insert(
            key("https://www.youtube-nocookie.com/^0tentacle://app", "yt-player-volume"),
            encode("1"),
        );
        content.insert(b"META:tentacle://app".to_vec(), vec![8, 1]);
        content.insert(b"VERSION".to_vec(), b"1".to_vec());
        let got = pairs_of(&content, ELECTRON_ORIGIN);
        assert_eq!(got.len(), 2);
        assert_eq!(got["tentacle_language"], "fr");
        assert_eq!(
            got["tentacle_user"], "{\"Name\":\"Zoé 🐙\"}",
            "UTF-16 avec un caractère hors du plan de base"
        );
    }

    #[test]
    fn an_unreadable_value_is_left_out_never_guessed() {
        let mut content = BTreeMap::new();
        content.insert(key(ELECTRON_ORIGIN, "tentacle_a"), vec![0, 0x3D]);
        content.insert(key(ELECTRON_ORIGIN, "tentacle_b"), vec![0, 0x00, 0xD8]);
        content.insert(key(ELECTRON_ORIGIN, "tentacle_c"), vec![7, b'x']);
        content.insert(key(ELECTRON_ORIGIN, "tentacle_d"), Vec::new());
        assert!(pairs_of(&content, ELECTRON_ORIGIN).is_empty());
    }
}
