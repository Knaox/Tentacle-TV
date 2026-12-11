//! LA PHOTO POSÉE ICI (C-29) : l'étiquette que rend l'envoi (`upload_photo`) prime, une minute, sur
//! celle des listes qui la tiennent d'un cache — la liste des comptes du serveur Tentacle (30 s,
//! vidée seulement quand l'envoi passe par son relais : en direct, elle l'ignore) et l'annuaire du
//! mode direct (`accounts/direct/people.rs`, relu au plus une fois par minute). Sans elle, la
//! nouvelle photo ne paraissait ni dans la barre ni dans Octave : la relecture qui suit l'envoi
//! rendait l'ancienne étiquette, et plus rien ne relisait ensuite.
//!
//! Passé la minute, ces caches ont été relus : leur réponse fait de nouveau foi (une photo changée
//! depuis un autre appareil l'emporte).

use crate::context::CoreContext;
use crate::family::rules::same_user_id;

/// Combien de temps la photo posée ici prime sur les listes (le plus long des caches qu'elle couvre).
pub const POSTED_PHOTO_MS: i64 = 60_000;

/// La dernière photo posée depuis cet appareil.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PostedPhoto {
    /// Le compte dont la photo a changé (le compte de la session à l'envoi).
    pub user_id: String,
    /// Sa nouvelle étiquette (`PrimaryImageTag`) ; `None` : Jellyfin n'en dit pas.
    pub image_tag: Option<String>,
    pub at_ms: i64,
}

impl PostedPhoto {
    /// Vaut-elle encore à `now` ? (Jamais posée : non.)
    pub fn fresh_at(&self, now: i64) -> bool {
        !self.user_id.is_empty() && (0..POSTED_PHOTO_MS).contains(&(now - self.at_ms))
    }

    /// L'étiquette à montrer pour `user_id` à `now` : `Some` quand la photo posée ici vaut encore
    /// pour ce compte (identifiant avec ou sans tirets) ; `None` : la liste fait foi.
    pub fn tag_for(&self, user_id: &str, now: i64) -> Option<Option<&str>> {
        (self.fresh_at(now) && same_user_id(&self.user_id, user_id)).then_some(self.image_tag.as_deref())
    }
}

/// Retient la photo que l'envoi vient de poser.
pub fn note_posted(context: &CoreContext, user_id: &str, image_tag: Option<String>) {
    let at_ms = context.now_ms();
    context.with_state(|posted: &mut PostedPhoto| {
        *posted = PostedPhoto {
            user_id: user_id.to_owned(),
            image_tag,
            at_ms,
        };
    });
}

/// La photo posée ici, si elle vaut encore.
pub fn fresh_posted(context: &CoreContext) -> Option<PostedPhoto> {
    let now = context.now_ms();
    context.read_state(|posted: &PostedPhoto| posted.fresh_at(now).then(|| posted.clone()))
}

/// L'étiquette posée ici pour `user_id`, si elle vaut encore (voir `PostedPhoto::tag_for`).
pub fn posted_tag(context: &CoreContext, user_id: &str) -> Option<Option<String>> {
    let now = context.now_ms();
    context.read_state(|posted: &PostedPhoto| posted.tag_for(user_id, now).map(|tag| tag.map(str::to_owned)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn posted(at_ms: i64) -> PostedPhoto {
        PostedPhoto {
            user_id: "abcd-ef01".to_owned(),
            image_tag: Some("neuve".to_owned()),
            at_ms,
        }
    }

    #[test]
    fn the_posted_tag_wins_for_its_account_during_one_minute() {
        let photo = posted(1_000);
        assert_eq!(
            photo.tag_for("ABCDEF01", 1_000),
            Some(Some("neuve")),
            "sans tirets, en capitales"
        );
        assert_eq!(
            photo.tag_for("abcd-ef01", 1_000 + POSTED_PHOTO_MS - 1),
            Some(Some("neuve"))
        );
        // Passé la minute, la liste fait de nouveau foi.
        assert_eq!(photo.tag_for("abcd-ef01", 1_000 + POSTED_PHOTO_MS), None);
        // Un autre compte : rien à corriger.
        assert_eq!(photo.tag_for("autre", 1_000), None);
    }

    #[test]
    fn nothing_posted_corrects_nothing() {
        assert!(!PostedPhoto::default().fresh_at(0));
        assert_eq!(PostedPhoto::default().tag_for("", 0), None);
        // Une horloge qui recule ne la rend pas éternelle.
        assert_eq!(posted(10_000).tag_for("abcdef01", 9_000), None);
    }
}
