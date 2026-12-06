//! Ce que la vue du chat du moteur apporte à la pile : chaque ligne du fil, chaque rafale de réactions.
use tentacle_client::ChatView;

use super::rules::{Body, Incoming, Stack};

/// Une vue du chat entre dans la pile : tout ce qui est nouveau, panneau du chat ouvert ou fermé, sur la
/// vidéo comme ailleurs dans l'app (retours du 06/12 : panneau ouvert hors du lecteur, rien n'entrait).
/// Rend vrai si la pile a changé.
pub fn take(stack: &mut Stack, view: &ChatView, self_id: Option<&str>, now: f64) -> bool {
    stack.ingest(view.group_id.as_deref(), incoming(view, self_id), now)
}

pub fn incoming(view: &ChatView, self_id: Option<&str>) -> Vec<Incoming> {
    let messages = view.rows.iter().map(|row| Incoming {
        seen_key: row.message.id.clone(),
        user_id: row.message.user_id.clone(),
        username: row.message.username.clone(),
        is_self: row.is_self,
        admin: row.is_admin,
        // Des emojis seuls : une bulle d'emoji, qui fusionne avec les réactions du même membre.
        body: if row.emoji_only {
            Body::Emoji {
                emoji: row.message.text.trim().to_owned(),
            }
        } else {
            Body::Text {
                text: row.message.text.clone(),
                header: row.message.header.clone(),
            }
        },
        count: 1,
    });
    let bursts = view.bursts.iter().filter_map(|burst| {
        let body = match (&burst.gif, &burst.emoji) {
            (Some(gif), _) => Body::Gif {
                url: gif.url.clone(),
                w: gif.w,
                h: gif.h,
            },
            (None, Some(emoji)) => Body::Emoji { emoji: emoji.clone() },
            (None, None) => return None,
        };
        // L'identifiant d'une rafale : `<membre>|<contenu>` (`reactionBursts`).
        let user_id = burst.id.split('|').next().unwrap_or_default().to_owned();
        Some(Incoming {
            seen_key: burst.last_key.clone(),
            is_self: self_id == Some(user_id.as_str()),
            user_id,
            username: burst.username.clone(),
            admin: false,
            body,
            count: burst.count.max(1.0) as u32,
        })
    });
    messages.chain(bursts).collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// Une vue du chat telle que le moteur la dit : le fil de la séance « g », panneau OUVERT.
    fn view(texts: &[(&str, &str)]) -> ChatView {
        let rows: Vec<_> = texts
            .iter()
            .map(|(id, text)| {
                json!({
                    "message": { "id": id, "userId": "ami", "username": "Ami", "text": text, "at": 0.0 },
                    "isSelf": false, "isAdmin": false, "first": true, "last": true, "emojiOnly": false,
                })
            })
            .collect();
        serde_json::from_value(json!({
            "groupId": "g", "rows": rows, "firstUnreadId": null, "unread": 0, "open": true,
            "toasts": [], "bursts": [], "typing": null, "quickReactions": [], "held": 0,
        }))
        .unwrap()
    }

    #[test]
    fn panneau_ouvert_le_message_recu_parait_quand_meme_en_bulle() {
        let mut stack = Stack::default();
        // L'arrivée dans la séance : le fil déjà là ne ressort pas.
        assert!(!take(&mut stack, &view(&[("m1", "déjà là")]), Some("moi"), 0.0));
        // Un message arrive, le panneau du chat ouvert (hors du lecteur comme sur la vidéo) : sa bulle paraît.
        assert!(take(
            &mut stack,
            &view(&[("m1", "déjà là"), ("m2", "coucou")]),
            Some("moi"),
            10.0
        ));
        let shown: Vec<_> = stack.bubbles().iter().map(|bubble| bubble.id.as_str()).collect();
        assert_eq!(shown, ["m2"]);
    }
}
