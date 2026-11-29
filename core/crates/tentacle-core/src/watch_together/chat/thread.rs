//! Le FIL du chat, en règles pures — portage de `apps/web/src/watchTogether/
//! chat/chatThread.ts` : les messages rangés en SUITES (même auteur, moins de
//! deux minutes), les emojis seuls (rendus en grand, sans bulle), le premier
//! message non lu à l'ouverture du panneau.
//!
//! ⚠️ « Emojis seuls » est une APPROXIMATION : le web tient les classes
//! Unicode (`Extended_Pictographic`) et le découpage en graphèmes
//! d'`Intl.Segmenter` ; ici, des plages de points de code et un découpage qui
//! colle les liants (ZWJ, variante, teinte de peau, touche) et apparie les
//! drapeaux. Une erreur ne coûte qu'une bulle de plus ou de moins.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::super::model::{WtChatMessage, is_admin_chat_message};

/// Au-delà de deux minutes de silence, un même auteur rouvre une suite.
pub const THREAD_RUN_GAP_MS: f64 = 120_000.0;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "WtThreadRow")]
pub struct ThreadRow {
    pub message: WtChatMessage,
    pub is_self: bool,
    /// Un message de l'administration : une ligne à part, hors des suites.
    pub is_admin: bool,
    /// Premier d'une suite : il porte l'avatar, le nom et l'heure.
    pub first: bool,
    /// Dernier d'une suite : ses coins se referment.
    pub last: bool,
    /// Un à trois emojis, rien d'autre.
    pub emoji_only: bool,
}

fn same_run(a: Option<&WtChatMessage>, b: Option<&WtChatMessage>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) if !is_admin_chat_message(a) && !is_admin_chat_message(b) => {
            a.user_id == b.user_id && (b.at - a.at).abs() <= THREAD_RUN_GAP_MS
        }
        _ => false,
    }
}

/// Les lignes du fil ; `break_before` : un message qui ouvre TOUJOURS une suite (la marque des non-lus).
pub fn build_thread(messages: &[WtChatMessage], self_id: Option<&str>, break_before: Option<&str>) -> Vec<ThreadRow> {
    messages
        .iter()
        .enumerate()
        .map(|(index, message)| {
            let previous = index.checked_sub(1).and_then(|i| messages.get(i));
            let next = messages.get(index + 1);
            let is_admin = is_admin_chat_message(message);
            ThreadRow {
                is_self: !is_admin && self_id.is_some_and(|id| message.user_id == id),
                is_admin,
                first: Some(message.id.as_str()) == break_before || !same_run(previous, Some(message)),
                last: next.is_some_and(|next| Some(next.id.as_str()) == break_before) || !same_run(Some(message), next),
                emoji_only: !is_admin && is_emoji_only(&message.text),
                message: message.clone(),
            }
        })
        .collect()
}

/// Le premier message NON LU : parmi les `unread` derniers des autres.
pub fn first_unread_id(messages: &[WtChatMessage], unread: u32, self_id: Option<&str>) -> Option<String> {
    let mut remaining = unread;
    let mut found = None;
    for message in messages.iter().rev() {
        if remaining == 0 {
            break;
        }
        if !is_admin_chat_message(message) && self_id.is_some_and(|id| message.user_id == id) {
            continue;
        }
        found = Some(message.id.clone());
        remaining -= 1;
    }
    found
}

fn is_glue(c: char) -> bool {
    matches!(c, '\u{200d}' | '\u{fe0f}' | '\u{20e3}' | '\u{1f3fb}'..='\u{1f3ff}' | '\u{e0020}'..='\u{e007f}')
}

fn is_regional(c: char) -> bool {
    ('\u{1f1e6}'..='\u{1f1ff}').contains(&c)
}

fn is_pictographic(c: char) -> bool {
    matches!(c,
        '\u{00a9}' | '\u{00ae}' | '\u{203c}' | '\u{2049}' | '\u{2122}' | '\u{2139}'
        | '\u{2194}'..='\u{21ff}' | '\u{2300}'..='\u{23ff}' | '\u{24c2}' | '\u{25aa}'..='\u{25fe}'
        | '\u{2600}'..='\u{27bf}' | '\u{2934}' | '\u{2935}' | '\u{2b00}'..='\u{2bff}' | '\u{3030}' | '\u{303d}'
        | '\u{3297}' | '\u{3299}' | '\u{1f000}'..='\u{1faff}')
}

/// Un à trois emojis, sans autre caractère que des espaces.
pub fn is_emoji_only(text: &str) -> bool {
    let compact: Vec<char> = text.chars().filter(|c| !c.is_whitespace()).collect();
    if compact.is_empty() || compact.iter().map(|c| c.len_utf16()).sum::<usize>() > 40 {
        return false;
    }
    let mut graphemes = 0;
    let mut index = 0;
    while index < compact.len() {
        let c = compact[index];
        if is_regional(c) {
            index += if compact.get(index + 1).is_some_and(|next| is_regional(*next)) {
                2
            } else {
                1
            };
        } else if is_pictographic(c)
            || (c.is_ascii_digit() || c == '#' || c == '*') && compact.get(index + 1).is_some_and(|n| is_glue(*n))
        {
            index += 1;
            // Les liants, et ce qu'un ZWJ joint, font partie du même graphème.
            while index < compact.len() && (is_glue(compact[index]) || compact[index - 1] == '\u{200d}') {
                index += 1;
            }
        } else {
            return false;
        }
        graphemes += 1;
        if graphemes > 3 {
            return false;
        }
    }
    graphemes > 0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message(id: &str, user: &str, at: f64, text: &str) -> WtChatMessage {
        WtChatMessage {
            id: id.to_owned(),
            user_id: user.to_owned(),
            username: user.to_owned(),
            text: text.to_owned(),
            at,
            from: None,
            header: None,
        }
    }

    #[test]
    fn runs_of_the_same_author_and_the_unread_mark() {
        let messages = vec![
            message("1", "a", 0.0, "salut"),
            message("2", "a", 60_000.0, "ça va"),
            message("3", "moi", 70_000.0, "oui"),
            message("4", "a", 400_000.0, "🔥"),
        ];
        let rows = build_thread(&messages, Some("moi"), None);
        assert!(rows[0].first && !rows[0].last);
        assert!(!rows[1].first && rows[1].last);
        assert!(rows[2].is_self && rows[2].first && rows[2].last);
        assert!(rows[3].emoji_only);
        let marked = build_thread(&messages, Some("moi"), Some("2"));
        assert!(marked[0].last && marked[1].first);
        assert_eq!(first_unread_id(&messages, 2, Some("moi")).as_deref(), Some("2"));
        assert_eq!(first_unread_id(&messages, 0, Some("moi")), None);
    }

    #[test]
    fn emoji_only_counts_graphemes_not_code_points() {
        assert!(is_emoji_only("👍"));
        assert!(is_emoji_only(" 🔥 🔥🔥 "));
        assert!(!is_emoji_only("🔥🔥🔥🔥"));
        assert!(is_emoji_only("👨‍👩‍👧"));
        assert!(is_emoji_only("🇫🇷"));
        assert!(is_emoji_only("👍🏽"));
        assert!(!is_emoji_only("ok 👍"));
        assert!(!is_emoji_only(""));
        assert!(!is_emoji_only("123"));
    }
}
