//! LES REPRISES DE L'ACCUEIL, et ce qu'on en montre quand la lecture rate : celles d'avant. Une lecture ratée n'est pas une
//! liste vide. Prise pour telle, elle faisait disparaître la scène de l'accueil quelques secondes, au retour d'une fiche.

use super::fetch::Remote;
use super::home;
use crate::context::CoreContext;
use crate::jellyfin::models::MediaItem;

/// Les dernières reprises lues, gardées tant que l'app est ouverte. Celles d'un compte ne servent pas à un autre.
#[derive(Default)]
struct LastResume(Option<(String, Vec<MediaItem>)>);

/// Retient ce que Jellyfin vient de dire, une liste vide comprise.
pub(super) fn remember(context: &CoreContext, user_id: &str, items: &[MediaItem]) {
    context.with_state(|last: &mut LastResume| last.0 = Some((user_id.to_owned(), items.to_vec())));
}

/// Les reprises à montrer.
#[derive(Default)]
pub(super) struct Resumes {
    pub items: Vec<MediaItem>,
    /// Lues à l'instant ; sinon ce sont celles d'avant, ou aucune.
    pub read: bool,
}

/// Les reprises du compte ; la lecture ratée : celles qu'il avait à la précédente.
pub(super) async fn resumes(remote: &Remote) -> Resumes {
    if let Ok(items) = home::resume(remote).await {
        return Resumes { items, read: true };
    }
    let items = remote.context.with_state(|last: &mut LastResume| match &last.0 {
        Some((owner, items)) if *owner == remote.user_id => items.clone(),
        _ => Vec::new(),
    });
    Resumes { items, read: false }
}
