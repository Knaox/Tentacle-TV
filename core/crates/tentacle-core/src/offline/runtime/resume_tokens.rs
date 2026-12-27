//! Les jetons de reprise de l'iPhone, tels que l'app 1.40 les rangeait : dans les réglages de la base, sous
//! `resume-token:<chemin du .part>`, en base64. Ils passent à côté du `.part` (`<part>.resume`), où le pilote
//! natif les cherche : un transfert mis en pause avant la mise à jour repart d'où il en était.

use rusqlite::params;

use super::local::with_base;
use crate::context::CoreContext;
use crate::offline::engine::meta::save_bytes;
use crate::session::rapid::codes::base64url_decode;

/// ⚠️ La clé des appareils d'aujourd'hui : elle ne se renomme pas.
const PREFIX: &str = "resume-token:";

fn decoded(token: &str) -> Option<Vec<u8>> {
    let plain = token.trim_end_matches('=').replace('+', "-").replace('/', "_");
    base64url_decode(&plain).filter(|bytes| !bytes.is_empty())
}

/// Une fois : le réglage part avec le jeton qu'il portait. Au mieux — sans lui, le titre repart de zéro.
pub(super) fn adopt(context: &CoreContext) {
    let _ = with_base(context, |opened| {
        let db = opened.engine.db();
        let tokens: Vec<(String, String)> = db
            .prepare("SELECT key, value FROM settings WHERE key LIKE 'resume-token:%'")
            .and_then(|mut statement| statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?.collect())
            .unwrap_or_default();
        for (key, token) in tokens {
            let part = key.strip_prefix(PREFIX).filter(|part| part.ends_with(".part"));
            if let (Some(part), Some(bytes)) = (part, decoded(&token)) {
                save_bytes(&opened.volume, &format!("{part}.resume"), &bytes);
            }
            let _ = db.execute("DELETE FROM settings WHERE key = ?", params![key]);
        }
        Ok(())
    });
}

#[cfg(test)]
mod tests {
    use super::decoded;

    #[test]
    fn the_app_of_before_wrote_plain_base64() {
        assert_eq!(decoded("AAH+/w=="), Some(vec![0, 1, 0xfe, 0xff]));
        assert_eq!(decoded(""), None);
        assert_eq!(decoded("é"), None);
    }
}
