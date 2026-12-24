//! LES GIF ET LES RÉACTIONS DANS LE FIL, règle PURE. Le moteur ne les garde que le temps de leur bulle : une fois
//! celle-ci partie, un GIF envoyé disparaissait de la conversation. Ici, chacun prend sa place entre les messages,
//! là où il est arrivé, et y reste tant qu'on est dans le groupe. Une rafale (la même réaction du même membre, tant
//! que sa bulle vit) reste un seul moment, dont le compte monte.
use std::collections::BTreeMap;

use tentacle_client::ChatView;

/// Au-delà, les plus anciens s'en vont.
const KEPT: usize = 80;

#[derive(Clone, Debug, PartialEq)]
pub enum What {
    Emoji(String),
    Gif {
        url: String,
        w: Option<f64>,
        h: Option<f64>,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Moment {
    /// Stable tant qu'il est dans le fil.
    pub key: u64,
    pub user_id: String,
    pub username: String,
    pub is_self: bool,
    pub what: What,
    pub count: u32,
    /// Le message après lequel il est arrivé ; rien : avant tout message.
    pub after: Option<String>,
    /// L'heure de l'appareil (ms).
    pub at: f64,
}

#[derive(Default)]
pub struct Moments {
    group: Option<String>,
    list: Vec<Moment>,
    /// Les rafales dont la bulle vit encore : leur identifiant, leur moment.
    live: BTreeMap<String, u64>,
    next: u64,
}

impl Moments {
    pub fn list(&self) -> &[Moment] {
        &self.list
    }

    /// Une vue du chat : les rafales nouvelles entrent, celles qui vivent encore montent.
    pub fn take(&mut self, view: &ChatView, self_id: Option<&str>, now: f64) {
        if self.group != view.group_id {
            *self = Self {
                group: view.group_id.clone(),
                next: self.next,
                ..Self::default()
            };
        }
        self.live
            .retain(|id, _| view.bursts.iter().any(|burst| burst.id == *id));
        for burst in &view.bursts {
            let count = burst.count.max(1.0) as u32;
            if let Some(key) = self.live.get(&burst.id) {
                if let Some(moment) = self.list.iter_mut().find(|moment| moment.key == *key) {
                    moment.count = count;
                }
                continue;
            }
            let what = match (&burst.gif, &burst.emoji) {
                (Some(gif), _) => What::Gif {
                    url: gif.url.clone(),
                    w: gif.w,
                    h: gif.h,
                },
                (None, Some(emoji)) => What::Emoji(emoji.clone()),
                (None, None) => continue,
            };
            // L'identifiant d'une rafale : `<membre>|<contenu>` (`reactionBursts`).
            let user_id = burst.id.split('|').next().unwrap_or_default().to_owned();
            self.next += 1;
            self.live.insert(burst.id.clone(), self.next);
            self.list.push(Moment {
                key: self.next,
                is_self: self_id == Some(user_id.as_str()),
                user_id,
                username: burst.username.clone(),
                what,
                count,
                after: view.rows.last().map(|row| row.message.id.clone()),
                at: now,
            });
        }
        let extra = self.list.len().saturating_sub(KEPT);
        self.list.drain(..extra);
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn view(group: &str, last: Option<&str>, bursts: &[(&str, &str, f64)]) -> ChatView {
        let rows: Vec<_> = last
            .iter()
            .map(|id| {
                json!({ "message": { "id": id, "userId": "ami", "username": "Ami", "text": "x", "at": 0.0 },
                    "isSelf": false, "isAdmin": false, "first": true, "last": true, "emojiOnly": false })
            })
            .collect();
        let bursts: Vec<_> = bursts
            .iter()
            .map(|(user, emoji, count)| {
                json!({ "id": format!("{user}|emoji:{emoji}"), "username": user, "emoji": emoji, "count": count,
                    "lastKey": format!("k{count}"), "lane": 0.0 })
            })
            .collect();
        serde_json::from_value(
            json!({ "groupId": group, "rows": rows, "firstUnreadId": null, "unread": 0,
            "open": true, "toasts": [], "bursts": bursts, "typing": null, "quickReactions": [], "held": 0 }),
        )
        .unwrap()
    }

    #[test]
    fn a_burst_is_one_moment_that_counts_and_stays_once_its_bubble_is_gone() {
        let mut moments = Moments::default();
        moments.take(&view("g", Some("m1"), &[("ami", "🔥", 1.0)]), Some("moi"), 10.0);
        moments.take(&view("g", Some("m1"), &[("ami", "🔥", 4.0)]), Some("moi"), 20.0);
        assert_eq!(moments.list().len(), 1);
        let fire = &moments.list()[0];
        assert_eq!(
            (fire.count, fire.after.as_deref(), fire.is_self),
            (4, Some("m1"), false)
        );
        // La bulle est partie : le moment reste. La même réaction, plus tard, en est un autre.
        moments.take(&view("g", Some("m2"), &[]), Some("moi"), 9_000.0);
        assert_eq!(moments.list().len(), 1);
        moments.take(&view("g", Some("m2"), &[("ami", "🔥", 1.0)]), Some("moi"), 9_500.0);
        assert_eq!(moments.list().len(), 2);
        // Un autre groupe repart d'un fil vide.
        moments.take(&view("h", None, &[("moi", "👍", 1.0)]), Some("moi"), 9_600.0);
        assert_eq!(moments.list().len(), 1);
        assert!(moments.list()[0].is_self && moments.list()[0].after.is_none());
    }
}
