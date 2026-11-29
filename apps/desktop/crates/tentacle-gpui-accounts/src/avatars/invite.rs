//! L'INVITATION UNIQUE de la galerie (`AvatarInvite.tsx`, `inviteRule.ts`) : un sujet SANS photo
//! — le compte en session personnelle, ou le profil de la session —, en ligne, se voit proposer la
//! galerie d'elle-même, UNE fois par sujet et par appareil (`tentacle_avatar_invite_seen`, gardé
//! par le moteur), jamais par-dessus un autre recouvrement (« Qui regarde ? », le rideau, une
//! modale). La règle est au moteur (`accounts/avatarInvite`) ; ici, le moment.
use gpui::App;
use tentacle_client::{AccountsAnswer, AccountsIntent, AvatarInviteContext, AvatarsAnswer, AvatarsIntent};
use tentacle_gpui_kit::components::modal;
use tentacle_gpui_kit::{engine, route};

use super::GalleryMode;

/// Quand l'offre de la session est lue : propose la galerie si le moteur le dit.
pub fn consider(subject: String, has_photo: Option<bool>, personal_or_photo_editable: bool, cx: &mut App) {
    // Après la porte des nouveautés (`useWhatsNewGate` → `decided`), jamais par-dessus elle.
    let busy = modal::is_open(cx)
        || crate::profiles::switch_is_open(cx)
        || route::current(cx).path == crate::profiles::PATH
        || !crate::whats_new::decided(cx);
    let context = AvatarInviteContext {
        eligible: true,
        subject_id: Some(subject.clone()),
        can_change_photo: personal_or_photo_editable,
        online: true,
        has_photo,
        busy,
        invited: Vec::new(),
    };
    let client = engine::client(cx);
    cx.spawn(async move |cx| {
        let intent = AccountsIntent::Avatars(AvatarsIntent::AvatarInvite { context });
        let invite = matches!(
            client.ask(intent).await,
            Ok(AccountsAnswer::Avatars(AvatarsAnswer::AvatarInvite(true)))
        );
        if !invite {
            return;
        }
        // Retenu AVANT d'ouvrir : fermée sans choix, la galerie ne revient pas.
        let seen = AccountsIntent::Avatars(AvatarsIntent::AvatarInvited {
            subject_id: subject,
            invited: true,
        });
        let _ = client.ask(seen).await;
        cx.update(|cx| super::open(GalleryMode::Invite, cx));
    })
    .detach();
}
