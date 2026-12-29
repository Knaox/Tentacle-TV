//! Ce que l'écran du chat lit : le fil, les non-lus, les aperçus, les bulles
//! de réactions (déjà regroupées), « X est en train d'écrire ».

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::super::constants::WT_CHAT_MAX_LENGTH;
use super::super::model::WtChatMessage;
use super::super::presentation::{WtTypingLabel, typing_label};
use super::super::reaction_bursts::{REACTION_BURST_MAX, WtReactionBurst, WtReactionLike, reaction_bursts};
use super::runtime::WtChat;
use super::thread::{ThreadRow, build_thread, first_unread_id};
use crate::context::CoreContext;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "WtChatView")]
pub struct ChatView {
    pub group_id: Option<String>,
    /// Le fil, rangé en suites ; la marque des non-lus passe au-dessus de `firstUnreadId`.
    pub rows: Vec<ThreadRow>,
    pub first_unread_id: Option<String>,
    pub unread: u32,
    pub open: bool,
    /// Les aperçus des messages reçus panneau fermé.
    pub toasts: Vec<WtChatMessage>,
    /// Les bulles de réactions à l'écran : une par membre et contenu, qui pulse.
    pub bursts: Vec<WtReactionBurst>,
    /// « X est en train d'écrire… » ; `null` : personne.
    pub typing: Option<WtTypingLabel>,
    /// Les réactions d'un clic, au-dessus du champ (`WT_QUICK_REACTIONS`).
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub quick_reactions: Vec<&'static str>,
    /// Les réactions et GIF retenus par le débit, qui partiront au retour d'un jeton (`outbox.rs`).
    #[serde(default)]
    pub held: u32,
    /// La plus longue saisie qui part.
    #[serde(default)]
    pub message_max: u32,
}

pub fn chat_view(context: &CoreContext) -> ChatView {
    let self_id = context.session.user_id();
    context.read_state(|chat: &WtChat| {
        let state = &chat.state;
        let likes: Vec<WtReactionLike> = state
            .reactions
            .iter()
            .map(|reaction| WtReactionLike {
                key: reaction.key.clone(),
                user_id: reaction.user_id.clone(),
                username: reaction.username.clone(),
                emoji: reaction.emoji.clone(),
                gif: reaction.gif.clone(),
                count: reaction.count,
            })
            .collect();
        let names: Vec<String> = state.typing.iter().map(|member| member.username.clone()).collect();
        // Ouvert : la marque relevée à l'ouverture ; fermé : ce qui serait marqué si on l'ouvrait.
        let first_unread = if state.open {
            state.unread_mark.clone()
        } else {
            first_unread_id(&state.messages, state.unread, self_id.as_deref())
        };
        ChatView {
            group_id: state.group_id.clone(),
            rows: build_thread(&state.messages, self_id.as_deref(), first_unread.as_deref()),
            first_unread_id: first_unread,
            unread: state.unread,
            open: state.open,
            toasts: state.toasts.clone(),
            bursts: reaction_bursts(&likes, REACTION_BURST_MAX),
            typing: typing_label(&names),
            quick_reactions: super::super::presentation::WT_QUICK_REACTIONS.to_vec(),
            held: chat.outbox.len() as u32,
            message_max: WT_CHAT_MAX_LENGTH as u32,
        }
    })
}
