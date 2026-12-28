//! « Recevoir les versions bêta » : une installation qui lit un flux de LIVRAISON (`stable` ou
//! `beta`, deux fichiers frères `updates/desktop/<canal>.json`) peut lire l'autre. Le choix est
//! retenu par l'appareil (`tentacle_app_update_channel` : « beta » ou « stable ») ; absent, le canal
//! compilé vaut. Le canal `dev`, une boutique ou un flux sans frère ne l'offrent pas : seul le
//! pilote connaît l'adresse et le dit au démarrage (`beta_offered`).
//!
//! Une installation compilée `beta` RETIENT son canal dès qu'elle démarre (28/12) : au cran store, le
//! flux `beta` propose le paquet de la stable, compilé `stable`. Sans choix retenu, ce paquet
//! relirait son propre canal : l'appareil quitterait la bêta sans l'avoir demandé, et sa période
//! d'essai, ouverte sous « 1.61.0+build », ne se reconnaîtrait plus sous « 1.61.0 ».
//!
//! Changer de canal oublie le manifeste tenu et le plancher du rejeu (les deux flux sont signés à
//! des dates indépendantes : la bêta d'hier passerait pour un rejeu après une stable d'aujourd'hui),
//! puis fait relire l'autre flux tout de suite (`AppUpdateCommand::Channel`). Revenir à `stable`
//! depuis une bêta plus récente ne fait rien redescendre : la règle ne propose jamais plus ancien.
//!
//! ⚠️ La clé et ses deux valeurs traversent le stockage : elles ne se renomment pas.

use super::AppUpdateCommand;
use super::rule::FeedReading;
use super::session::{Session, command, persist};
use crate::context::CoreContext;

/// Le canal choisi sur cet appareil.
pub const CHANNEL_KEY: &str = "tentacle_app_update_channel";
pub const BETA: &str = "beta";
pub const STABLE: &str = "stable";

/// Le canal à lire (pur) : le choix retenu s'il est offert et valable, sinon le canal compilé.
pub fn chosen_channel(compiled: &str, offered: bool, stored: Option<&str>) -> String {
    match stored {
        Some(choice @ (BETA | STABLE)) if offered => choice.to_owned(),
        _ => compiled.to_owned(),
    }
}

/// Le canal lu à ce lancement ; une installation compilée `beta` sans choix retenu le retient ici.
/// Un stockage qui refuse ne change rien : le canal compilé vaut encore.
pub(super) async fn channel_at_start(context: &CoreContext, compiled: &str, offered: bool) -> String {
    let store = &context.services.store;
    let stored = store.get(CHANNEL_KEY).await.ok().flatten();
    if stored.is_none() && offered && compiled == BETA {
        let _ = store.set(CHANNEL_KEY, BETA).await;
    }
    chosen_channel(compiled, offered, stored.as_deref())
}

/// Le geste « Recevoir les versions bêta » ; sans effet là où le choix n'est pas offert.
pub async fn set_beta(context: &CoreContext, on: bool) {
    let offered = context.read_state(|session: &Session| {
        session
            .started
            .as_ref()
            .is_some_and(|started| started.enabled && started.beta_offered)
    });
    if !offered {
        return;
    }
    let channel = if on { BETA } else { STABLE };
    if context.services.store.set(CHANNEL_KEY, channel).await.is_err() {
        return;
    }
    if context.with_state(|session: &mut Session| switch(session, channel)) {
        persist(context).await;
        command(
            context,
            AppUpdateCommand::Channel {
                channel: channel.to_owned(),
            },
        );
    }
}

/// Passe la session sur `channel` (pur) ; faux s'il était déjà lu.
pub(super) fn switch(session: &mut Session, channel: &str) -> bool {
    let Some(started) = session.started.as_mut() else {
        return false;
    };
    if started.feed_channel == channel {
        return false;
    }
    channel.clone_into(&mut started.feed_channel);
    session.feed = FeedReading::NotChecked;
    session.memory.last_issued_at = 0;
    session.last_check = "";
    session.checking = true;
    // « Mettre à jour » demandé pour une version de l'autre flux : la demande tombe avec lui.
    session.requested = None;
    true
}

#[cfg(test)]
mod tests {
    use super::{BETA, STABLE, chosen_channel};

    #[test]
    fn the_stored_choice_wins_only_where_it_is_offered() {
        assert_eq!(chosen_channel(STABLE, true, Some(BETA)), BETA);
        assert_eq!(chosen_channel(BETA, true, Some(STABLE)), STABLE);
        assert_eq!(
            chosen_channel(BETA, true, None),
            BETA,
            "rien de retenu : le canal compilé"
        );
        assert_eq!(
            chosen_channel("dev", false, Some(BETA)),
            "dev",
            "le canal dev ne l'offre pas"
        );
        assert_eq!(
            chosen_channel(STABLE, true, Some("dev")),
            STABLE,
            "une valeur inconnue ne compte pas"
        );
    }
}
