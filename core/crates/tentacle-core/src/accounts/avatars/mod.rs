//! LES AVATARS : la troupe dessinée (`catalog`) et l'invitation unique à en
//! choisir un (`invite`). Identique avec ou sans serveur : la photo est celle
//! du compte Jellyfin.

mod catalog;
mod door;
mod invite;
mod posted;
#[cfg(test)]
mod posted_tests;
mod served;
#[cfg(test)]
mod tests;
mod upload;
#[cfg(test)]
mod upload_tests;

pub use catalog::{AVATAR_CHARACTERS, AVATAR_COLLECTIONS, AvatarCharacter, avatars_of, find_avatar};
pub use door::{AvatarInvitedList, AvatarTroupe, AvatarsAnswer, AvatarsIntent, handle_avatars};
pub use invite::{
    AVATAR_INVITE_ROUND_KEY, AVATAR_INVITE_SEEN_KEY, AvatarInviteContext, AvatarInviteRound, AvatarInviteSubject,
    AvatarInviteSubjectInput, AvatarProfilePhoto, MOBILE_AVATAR_INVITE_ROUND, avatar_invite_subject,
    honor_avatar_invite_round, parse_invited_subjects, should_invite_to_avatars, with_subject_invited,
    without_subject_invited,
};
pub use posted::{POSTED_PHOTO_MS, PostedPhoto, fresh_posted, note_posted, posted_tag};
pub use upload::{AvatarPhoto, MAX_PHOTO_BASE64, photo_content_type, photo_is_acceptable, upload_photo};
