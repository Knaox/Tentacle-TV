//! Les BULLES du chat à l'écran, en règles pures (l'heure leur est donnée) : ce qui entre, ce qui
//! fusionne, combien restent, quand elles partent.
//!
//! - Tout message du fil arrivé APRÈS l'ouverture de la séance entre — les miens compris (demande 2
//!   du 05/12 : « que je voie en pop-up ce que j'écris ») ; le fil déjà là à l'arrivée ne ressort pas.
//! - Un GIF, un emoji (réaction ou message fait d'emojis seuls) : une bulle par MEMBRE et par CONTENU,
//!   la clé de la règle partagée `reactionBursts` (`<membre>|emoji:🔥`, `<membre>|gif:<adresse>`) — une
//!   rafale ne fait jamais une bulle par clic : la bulle garde sa place, son compte monte et pulse, et
//!   sa vie repart.
//! - Quatre bulles au plus : la cinquième pousse la plus ANCIENNE dehors ; l'ordre est celui
//!   d'arrivée (la plus récente en bas, près de la bulle du chat), jamais rebattu par une pulsation.
//! - Une bulle vit 5 s (`WT_CHAT_TOAST_TTL_MS`), un long texte un peu plus (9 s au plus), un emoji 3 s
//!   après sa dernière pulsation ; elle part en 220 ms (fondu), puis quitte la pile.
use std::collections::VecDeque;

pub const MAX_SHOWN: usize = 4;
pub const TEXT_TTL_MS: f64 = 5_000.0;
/// Au-delà de 60 signes, 40 ms de lecture par signe, jusqu'à 9 s.
const TEXT_READ_FROM: usize = 60;
const TEXT_PER_CHAR_MS: f64 = 40.0;
const TEXT_TTL_MAX_MS: f64 = 9_000.0;
pub const EMOJI_TTL_MS: f64 = 3_000.0;
pub const GIF_TTL_MS: f64 = 5_000.0;
pub const EXIT_MS: f64 = 220.0;
/// Les clés déjà vues qu'on retient (un message, la dernière réaction d'une rafale).
const SEEN_KEPT: usize = 256;

#[derive(Clone, Debug, PartialEq)]
pub enum Body {
    Text {
        text: String,
        header: Option<String>,
    },
    Emoji {
        emoji: String,
    },
    Gif {
        url: String,
        w: Option<f64>,
        h: Option<f64>,
    },
}

/// Ce que le chat apporte : un message du fil, ou une rafale de réactions (déjà regroupée par le moteur).
#[derive(Clone, Debug, PartialEq)]
pub struct Incoming {
    /// L'identifiant du message, ou la clé de la DERNIÈRE réaction de la rafale.
    pub seen_key: String,
    pub user_id: String,
    pub username: String,
    pub is_self: bool,
    pub admin: bool,
    pub body: Body,
    /// Le compte annoncé par le moteur pour une rafale (1 pour un message).
    pub count: u32,
}

impl Incoming {
    /// La clé de fusion : celle de `reactionBursts` pour un emoji ou un GIF ; un texte ne fusionne pas.
    fn fuse_key(&self) -> Option<String> {
        match &self.body {
            Body::Emoji { emoji } => Some(format!("{}|emoji:{emoji}", self.user_id)),
            Body::Gif { url, .. } => Some(format!("{}|gif:{url}", self.user_id)),
            Body::Text { .. } => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Bubble {
    /// Stable tant qu'elle vit (la clé de fusion, ou l'identifiant du message).
    pub id: String,
    pub user_id: String,
    pub username: String,
    pub is_self: bool,
    pub admin: bool,
    pub body: Body,
    pub count: u32,
    /// Change à chaque pulsation : l'animation rejoue.
    pub pulse: u32,
    pub born: f64,
    pub expires: f64,
    /// Elle s'en va depuis cet instant.
    pub leaving: Option<f64>,
}

impl Bubble {
    pub fn alive(&self) -> bool {
        self.leaving.is_none()
    }
}

/// PUR : combien de temps une bulle reste.
pub fn ttl(body: &Body) -> f64 {
    match body {
        Body::Text { text, .. } => {
            let extra = text.chars().count().saturating_sub(TEXT_READ_FROM) as f64 * TEXT_PER_CHAR_MS;
            (TEXT_TTL_MS + extra).min(TEXT_TTL_MAX_MS)
        }
        Body::Emoji { .. } => EMOJI_TTL_MS,
        Body::Gif { .. } => GIF_TTL_MS,
    }
}

#[derive(Default)]
pub struct Stack {
    bubbles: Vec<Bubble>,
    seen: VecDeque<String>,
    group: Option<String>,
    seeded: bool,
}

impl Stack {
    pub fn bubbles(&self) -> &[Bubble] {
        &self.bubbles
    }

    fn mark_seen(&mut self, key: &str) -> bool {
        if self.seen.iter().any(|seen| seen == key) {
            return false;
        }
        self.seen.push_back(key.to_owned());
        if self.seen.len() > SEEN_KEPT {
            self.seen.pop_front();
        }
        true
    }

    /// Ce que montre le chat maintenant. `show` faux (le fil est déjà sous les yeux) : rien n'entre, et ce
    /// qui est à l'écran s'en va. Rend vrai si la pile a changé.
    pub fn ingest(&mut self, group: Option<&str>, incoming: Vec<Incoming>, show: bool, now: f64) -> bool {
        if self.group.as_deref() != group {
            let had = !self.bubbles.is_empty();
            *self = Self {
                group: group.map(str::to_owned),
                ..Self::default()
            };
            if group.is_none() {
                return had;
            }
        }
        // La première vue d'une séance : ce qui est déjà là est vu, rien ne ressort.
        if !self.seeded {
            self.seeded = true;
            for item in &incoming {
                self.mark_seen(&item.seen_key);
            }
            return false;
        }
        let mut changed = false;
        if !show {
            changed |= self.dismiss(now);
        }
        for item in incoming {
            if !self.mark_seen(&item.seen_key) || !show {
                continue;
            }
            changed = true;
            self.push(item, now);
        }
        changed
    }

    fn push(&mut self, item: Incoming, now: f64) {
        let expires = now + ttl(&item.body);
        let key = item.fuse_key();
        if let Some(key) = &key
            && let Some(bubble) = self.bubbles.iter_mut().find(|b| b.alive() && &b.id == key)
        {
            // La même réaction du même membre : la bulle reste, son compte monte et pulse.
            bubble.count = (bubble.count + 1).max(item.count);
            bubble.pulse += 1;
            bubble.expires = expires;
            return;
        }
        self.bubbles.push(Bubble {
            id: key.unwrap_or_else(|| item.seen_key.clone()),
            user_id: item.user_id,
            username: item.username,
            is_self: item.is_self,
            admin: item.admin,
            body: item.body,
            count: item.count.max(1),
            pulse: 0,
            born: now,
            expires,
            leaving: None,
        });
        // Au-delà de quatre, la plus ancienne s'en va.
        let alive = self.bubbles.iter().filter(|b| b.alive()).count();
        for bubble in self
            .bubbles
            .iter_mut()
            .filter(|b| b.alive())
            .take(alive.saturating_sub(MAX_SHOWN))
        {
            bubble.leaving = Some(now);
        }
    }

    /// Toutes s'en vont.
    pub fn dismiss(&mut self, now: f64) -> bool {
        let mut changed = false;
        for bubble in self.bubbles.iter_mut().filter(|b| b.alive()) {
            bubble.leaving = Some(now);
            changed = true;
        }
        changed
    }

    /// Le temps passe : les bulles échues partent, celles parties quittent la pile.
    pub fn tick(&mut self, now: f64) -> bool {
        let before = self.bubbles.clone();
        for bubble in &mut self.bubbles {
            if bubble.alive() && now >= bubble.expires {
                bubble.leaving = Some(now);
            }
        }
        self.bubbles
            .retain(|bubble| bubble.leaving.is_none_or(|since| now < since + EXIT_MS));
        before != self.bubbles
    }

    /// Le prochain instant où `tick` changera quelque chose.
    pub fn next_deadline(&self) -> Option<f64> {
        self.bubbles
            .iter()
            .map(|bubble| bubble.leaving.map_or(bubble.expires, |since| since + EXIT_MS))
            .min_by(f64::total_cmp)
    }
}

/// PUR : la hauteur prévue d'une bulle (pour qu'une pile ne monte jamais sous le haut de l'écran).
pub fn estimated_height(bubble: &Bubble) -> f32 {
    match &bubble.body {
        Body::Text { header: Some(_), .. } => 84.0,
        Body::Text { .. } => 64.0,
        Body::Emoji { .. } => 62.0,
        Body::Gif { .. } => 132.0,
    }
}

/// PUR : à partir de quel rang la pile tient dans `budget` (les plus récentes d'abord ; la dernière
/// toujours, même trop haute).
pub fn first_fitting(heights: &[f32], gap: f32, budget: f32) -> usize {
    let mut used = 0.0;
    for (index, height) in heights.iter().enumerate().rev() {
        used += height + if used > 0.0 { gap } else { 0.0 };
        if used > budget && index + 1 < heights.len() {
            return index + 1;
        }
    }
    0
}

#[cfg(test)]
#[path = "rules_tests.rs"]
mod tests;
