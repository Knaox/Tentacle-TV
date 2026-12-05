//! Ce que la vue du chat du moteur apporte à la pile : chaque ligne du fil, chaque rafale de réactions.
use tentacle_client::ChatView;

use super::rules::{Body, Incoming};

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
