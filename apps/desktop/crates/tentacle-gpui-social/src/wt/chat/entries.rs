//! LE FIL TEL QU'IL SE MONTRE, règle PURE : les messages du moteur et les moments (`moments.rs`) dans l'ordre, rangés
//! en suites — un visage et un nom pour ce qu'une même personne dit d'affilée —, et l'heure posée au milieu
//! seulement quand la conversation a dormi.
use tentacle_client::ChatView;

use super::moments::{Moment, What};

/// Un silence de cette longueur : l'heure se dit.
const PAUSE_MS: f64 = 10.0 * 60_000.0;

#[derive(Clone, Debug, PartialEq)]
pub enum Said {
    /// Un message : son rang dans `ChatView::rows`.
    Row(usize),
    /// Des réactions d'affilée du même membre (leurs rangs dans les moments).
    Reactions(Vec<usize>),
    Gif(usize),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub said: Said,
    pub user_id: String,
    pub is_self: bool,
    pub at: f64,
    /// Premier, dernier de ce que cette personne dit d'affilée.
    pub first: bool,
    pub last: bool,
    /// L'heure se dit au-dessus.
    pub timed: bool,
}

fn push_moment(out: &mut Vec<Entry>, rank: usize, moment: &Moment, moments: &[Moment]) {
    let emoji = matches!(moment.what, What::Emoji(_));
    // Deux réactions qui se suivent, du même membre : une seule ligne.
    if emoji
        && let Some(Entry {
            said: Said::Reactions(ranks),
            user_id,
            ..
        }) = out.last_mut()
        && *user_id == moment.user_id
        && ranks
            .last()
            .is_some_and(|last| moment.at - moments[*last].at < 60_000.0)
    {
        ranks.push(rank);
        return;
    }
    out.push(Entry {
        said: if emoji {
            Said::Reactions(vec![rank])
        } else {
            Said::Gif(rank)
        },
        user_id: moment.user_id.clone(),
        is_self: moment.is_self,
        at: moment.at,
        first: true,
        last: true,
        timed: false,
    });
}

pub fn entries(view: &ChatView, moments: &[Moment]) -> Vec<Entry> {
    let mut out: Vec<Entry> = Vec::with_capacity(view.rows.len() + moments.len());
    let mut breaks = Vec::new();
    let after = |id: Option<&str>, out: &mut Vec<Entry>| {
        for (rank, moment) in moments.iter().enumerate() {
            if moment.after.as_deref() == id {
                push_moment(out, rank, moment, moments);
            }
        }
    };
    after(None, &mut out);
    for (rank, row) in view.rows.iter().enumerate() {
        // Le moteur ouvre une suite : autre auteur, deux minutes de silence, la marque des non-lus.
        breaks.push((out.len(), row.first || row.is_admin));
        out.push(Entry {
            said: Said::Row(rank),
            user_id: row.message.user_id.clone(),
            is_self: row.is_self,
            at: row.message.at,
            first: true,
            last: true,
            timed: false,
        });
        after(Some(&row.message.id), &mut out);
    }
    for index in 0..out.len() {
        let opens = breaks.iter().any(|(at, opens)| *at == index && *opens);
        let (before, here) = (index.checked_sub(1).map(|before| &out[before]), &out[index]);
        let timed = before.is_none_or(|before| here.at - before.at >= PAUSE_MS);
        let first = timed || opens || before.is_none_or(|before| before.user_id != here.user_id);
        (out[index].first, out[index].timed) = (first, timed);
        if index > 0 {
            out[index - 1].last = first;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn view(rows: &[(&str, &str, f64, bool)]) -> ChatView {
        let rows: Vec<_> = rows
            .iter()
            .map(|(id, user, at, first)| {
                json!({ "message": { "id": id, "userId": user, "username": user, "text": "x", "at": at },
                    "isSelf": *user == "moi", "isAdmin": false, "first": first, "last": false, "emojiOnly": false })
            })
            .collect();
        serde_json::from_value(
            json!({ "groupId": "g", "rows": rows, "firstUnreadId": null, "unread": 0,
            "open": true, "toasts": [], "bursts": [], "typing": null, "quickReactions": [], "held": 0 }),
        )
        .unwrap()
    }

    fn moment(key: u64, user: &str, gif: bool, after: Option<&str>, at: f64) -> Moment {
        Moment {
            key,
            user_id: user.to_owned(),
            username: user.to_owned(),
            is_self: user == "moi",
            what: if gif {
                What::Gif {
                    url: "u".to_owned(),
                    w: None,
                    h: None,
                }
            } else {
                What::Emoji("🔥".to_owned())
            },
            count: 1,
            after: after.map(str::to_owned),
            at,
        }
    }

    #[test]
    fn gifs_and_reactions_take_their_place_and_join_the_run_of_their_author() {
        let view = view(&[("1", "ami", 0.0, true), ("2", "moi", 5_000.0, true)]);
        let moments = [
            moment(1, "ami", true, Some("1"), 1_000.0),
            moment(2, "moi", false, Some("2"), 6_000.0),
            moment(3, "moi", false, Some("2"), 7_000.0),
        ];
        let entries = entries(&view, &moments);
        let said: Vec<_> = entries.iter().map(|entry| entry.said.clone()).collect();
        // Les deux réactions d'affilée font une ligne.
        assert_eq!(
            said,
            [Said::Row(0), Said::Gif(0), Said::Row(1), Said::Reactions(vec![1, 2])]
        );
        let ends: Vec<_> = entries.iter().map(|entry| (entry.first, entry.last)).collect();
        assert_eq!(ends, [(true, false), (false, true), (true, false), (false, true)]);
    }

    #[test]
    fn the_hour_is_said_at_the_start_and_after_a_long_silence_only() {
        let minute = 60_000.0;
        let view = view(&[
            ("1", "ami", 0.0, true),
            ("2", "ami", minute, false),
            ("3", "ami", 12.0 * minute, true),
        ]);
        let timed: Vec<_> = entries(&view, &[]).iter().map(|entry| entry.timed).collect();
        assert_eq!(timed, [true, false, true]);
        assert!(entries(&self::view(&[]), &[]).is_empty());
    }
}
