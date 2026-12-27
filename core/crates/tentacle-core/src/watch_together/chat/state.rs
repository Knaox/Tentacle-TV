//! L'ÉTAT du chat de groupe d'un appareil — portage du réducteur de
//! `api-client/watchTogether/chat/chatState.ts`, à l'identique (fil, non-lus,
//! aperçus panneau fermé, réactions flottantes et leurs rafales, « en train
//! d'écrire »). Règle pure : l'heure lui est donnée.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::super::constants::{WT_REACTION_GROUP_MS, WT_TYPING_TTL_MS};
use super::super::model::WtChatMessage;
use super::super::reaction_bursts::WtGifRef;

/// Aperçus empilés au plus à la fois.
pub const WT_CHAT_TOAST_MAX: usize = 4;
/// Réactions flottantes au plus à la fois : au-delà, les plus anciennes partent.
pub const WT_FLOAT_MAX: usize = 40;

/// Une réaction éphémère à l'écran : emoji OU GIF.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "WtFloatingReaction")]
pub struct FloatingReaction {
    pub key: String,
    pub user_id: String,
    pub username: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub emoji: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub gif: Option<WtGifRef>,
    /// La même réaction du même membre en rafale : une seule, comptée (« 🔥 ×5 »).
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub count: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub added_at: Option<f64>,
}

/// Un AUTRE membre qui tape, jusqu'à `expires_at`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, rename = "WtTypingMember")]
pub struct TypingMember {
    pub user_id: String,
    pub username: String,
    pub expires_at: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChatState {
    /// Le groupe du fil (garde au changement de groupe).
    pub group_id: Option<String>,
    pub messages: Vec<WtChatMessage>,
    pub unread: u32,
    pub open: bool,
    pub reactions: Vec<FloatingReaction>,
    pub toasts: Vec<WtChatMessage>,
    pub typing: Vec<TypingMember>,
    /// Le premier non lu RELEVÉ à l'ouverture du panneau (l'ouverture remet le compte à zéro) :
    /// la marque « Nouveaux messages » passe au-dessus de lui tant que le panneau reste ouvert.
    pub unread_mark: Option<String>,
    /// Le serveur a envoyé le fil de ce groupe.
    pub has_history: bool,
}

impl ChatState {
    /// Le fil canonique du serveur (entrée, rechargement) : remplace tout, même par un fil vide.
    pub fn history(&mut self, group_id: String, messages: Vec<WtChatMessage>) {
        self.group_id = Some(group_id);
        self.has_history = true;
        self.messages = messages;
        if self.open {
            self.unread = 0;
        }
    }

    /// Un message ; `false` : déjà connu (l'historique peut recouvrir le direct).
    pub fn message(&mut self, message: WtChatMessage, from_self: bool) -> bool {
        if self.messages.iter().any(|known| known.id == message.id) {
            return false;
        }
        let show_toast = !self.open && !from_self;
        // Le message est parti : son auteur n'« écrit » plus.
        self.typing.retain(|member| member.user_id != message.user_id);
        if show_toast {
            self.unread += 1;
            self.toasts.push(message.clone());
            let excess = self.toasts.len().saturating_sub(WT_CHAT_TOAST_MAX);
            self.toasts.drain(..excess);
        }
        self.messages.push(message);
        true
    }

    /// Une réaction de plus. La MÊME du même membre, moins de `WT_REACTION_GROUP_MS` après la
    /// précédente encore à l'écran, la remplace avec son compte + 1 (nouvelle clé : l'animation repart).
    pub fn add_reaction(&mut self, next: FloatingReaction) {
        if let (Some(emoji), Some(added_at)) = (next.emoji.as_deref(), next.added_at) {
            let previous = self
                .reactions
                .iter()
                .rposition(|reaction| reaction.user_id == next.user_id && reaction.emoji.as_deref() == Some(emoji));
            if let Some(index) = previous
                && let Some(at) = self.reactions[index].added_at
                && added_at - at < WT_REACTION_GROUP_MS
            {
                let count = self.reactions[index].count.unwrap_or(1.0) + 1.0;
                self.reactions.remove(index);
                self.reactions.push(FloatingReaction {
                    count: Some(count),
                    ..next
                });
                self.trim_reactions();
                return;
            }
        }
        self.reactions.push(next);
        self.trim_reactions();
    }

    fn trim_reactions(&mut self) {
        let excess = self.reactions.len().saturating_sub(WT_FLOAT_MAX);
        self.reactions.drain(..excess);
    }

    pub fn typing(&mut self, user_id: &str, username: &str, typing: bool, now: f64) {
        self.typing.retain(|member| member.user_id != user_id);
        if typing {
            self.typing.push(TypingMember {
                user_id: user_id.to_owned(),
                username: username.to_owned(),
                expires_at: now + WT_TYPING_TTL_MS,
            });
        }
    }

    /// Retire ceux dont l'indicateur a expiré ; `true` si quelque chose a changé.
    pub fn prune_typing(&mut self, now: f64) -> bool {
        let before = self.typing.len();
        self.typing.retain(|member| member.expires_at > now);
        before != self.typing.len()
    }

    pub fn expire_reaction(&mut self, key: &str) -> bool {
        let before = self.reactions.len();
        self.reactions.retain(|reaction| reaction.key != key);
        before != self.reactions.len()
    }

    pub fn expire_toast(&mut self, id: &str) -> bool {
        let before = self.toasts.len();
        self.toasts.retain(|message| message.id != id);
        before != self.toasts.len()
    }

    /// Ouvert : les aperçus deviennent redondants avec le fil visible.
    pub fn set_open(&mut self, open: bool, self_id: Option<&str>) {
        self.unread_mark = if open && !self.open {
            super::thread::first_unread_id(&self.messages, self.unread, self_id)
        } else if open {
            self.unread_mark.take()
        } else {
            None
        };
        self.open = open;
        if open {
            self.unread = 0;
            self.toasts.clear();
        }
    }
}
