//! LES MESSAGES DU GROUPE HORS DU FILM, en règle pure : ce qui arrive se RANGE dans un seul avis, il ne s'empile pas. Le dernier
//! venu se lit en entier, un compte dit combien d'autres attendent dessous. Une rafale d'un même membre (« 🔥 ×10 ») est UNE
//! nouvelle. Portage de `awayPile.ts`.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::super::chat::view::ChatView;
use super::super::model::is_admin_chat_message;
use super::super::reaction_bursts::WtGifRef;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "WtAwayNote")]
pub struct AwayNote {
    /// Change à chaque nouvelle : l'avis pulse.
    pub key: String,
    pub user_id: String,
    pub name: String,
    /// Un message de l'administration : une cloche, pas un visage.
    pub admin: bool,
    pub text: Option<String>,
    pub emoji: Option<String>,
    pub gif: Option<WtGifRef>,
    /// Une réaction répétée : « ×7 ».
    pub times: f64,
}

/// Une nouvelle, et de quoi reconnaître celle qui la prolonge.
struct News {
    note: AwayNote,
    same: String,
}

#[derive(Default)]
pub(super) struct Pile {
    pub note: Option<AwayNote>,
    pub under: u32,
    /// Ce qui a déjà été montré ou écarté, tant que le moteur le redit.
    known: Vec<String>,
    /// Le message dont le temps court.
    pub timed: Option<String>,
}

/// Les messages puis les réactions, dans l'ordre du chat ; jamais les siennes.
fn news_of(chat: &ChatView, me: Option<&str>) -> Vec<News> {
    let messages = chat.toasts.iter().map(|message| News {
        same: message.id.clone(),
        note: AwayNote {
            key: message.id.clone(),
            user_id: message.user_id.clone(),
            name: message.username.clone(),
            admin: is_admin_chat_message(message),
            text: Some(match message.header.as_deref().filter(|header| !header.is_empty()) {
                Some(header) => format!("{header} — {}", message.text),
                None => message.text.clone(),
            }),
            emoji: None,
            gif: None,
            times: 1.0,
        },
    });
    let reactions = chat.bursts.iter().map(|burst| News {
        same: burst.id.clone(),
        note: AwayNote {
            key: burst.last_key.clone(),
            user_id: burst.id.split('|').next().unwrap_or_default().to_owned(),
            name: burst.username.clone(),
            admin: false,
            text: None,
            emoji: burst.emoji.clone(),
            gif: burst.gif.clone(),
            times: burst.count,
        },
    });
    messages
        .chain(reactions)
        .filter(|news| Some(news.note.user_id.as_str()) != me)
        .collect()
}

impl Pile {
    /// `showing` faux (Octave, le film, une saisie, le chat ouvert) : c'est entendu, mais rien ne paraît, ni maintenant ni après.
    pub fn hear(&mut self, chat: &ChatView, me: Option<&str>, showing: bool) {
        let news = news_of(chat, me);
        let known = news
            .iter()
            .flat_map(|news| [news.note.key.clone(), news.same.clone()])
            .collect();
        let before = std::mem::replace(&mut self.known, known);
        if !showing {
            return self.clear();
        }
        let is_new = |key: &String| !before.contains(key);
        let fresh: Vec<&News> = news.iter().filter(|news| is_new(&news.note.key)).collect();
        let Some(last) = fresh.last() else { return };
        // Une réaction de plus dans la même rafale nourrit la sienne : ce n'est pas un message de plus.
        let added = fresh.iter().filter(|news| is_new(&news.same)).count() as u32;
        let above = if self.note.is_some() { self.under + 1 } else { 0 };
        self.under = (above + added).saturating_sub(1);
        self.note = Some(last.note.clone());
    }

    /// L'avis a fait son temps, ou on l'a poussé : ce qu'il a dit ne revient pas.
    pub fn clear(&mut self) {
        self.note = None;
        self.under = 0;
        self.timed = None;
    }
}
