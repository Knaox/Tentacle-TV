//! LA CONVERSION LAISSÉE par une app tuée en pleine lecture (balayée, arrêtée par le système, plantée) : rien n'a pu la
//! rendre, Jellyfin convertit encore pour personne. Sa trace est gardée sur l'appareil ; le lancement suivant la libère.
//!
//! La trace n'est pas effacée quand tout finit bien : au pire, un arrêt demandé pour rien (204). Seulement sur un
//! téléphone : le bureau rend toujours sa conversion en se fermant.

use serde::{Deserialize, Serialize};

use super::order::{PlayerLoad, PlayerStreamKind};
use super::seat::Seat;
use crate::context::CoreContext;
use crate::playback::tracking::reporter::kill_transcode;

/// ⚠️ La clé et sa forme traversent : elles sont sur les téléphones depuis la 1.40.
const KEY: &str = "tentacle_encodage_en_cours";

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Leftover {
    play_session_id: String,
    /// L'adresse de Jellyfin quand elle a commencé : un autre serveur n'en saurait rien.
    base_url: String,
}

fn base_url(context: &CoreContext) -> Option<String> {
    Some(context.jellyfin().ok()?.access().base_url.clone())
}

impl Seat {
    /// Une conversion part sur un téléphone : on la note.
    pub(super) fn note_conversion(&self, load: &PlayerLoad) {
        if load.kind != PlayerStreamKind::Hls {
            return;
        }
        let id = self.with(|session| {
            let stream = session.stream.as_ref().filter(|_| session.on_a_phone())?;
            stream.play_session_id.clone()
        });
        let (Some(Some(play_session_id)), Some(base_url)) = (id, base_url(&self.context)) else {
            return;
        };
        let note = Leftover {
            play_session_id,
            base_url,
        };
        let context = self.context.clone();
        self.spawn(async move {
            if let Ok(text) = serde_json::to_string(&note) {
                // Un stockage indisponible : Jellyfin finira par s'en rendre compte.
                let _ = context.services.store.set(KEY, &text).await;
            }
        });
    }
}

/// Au lancement : libère la conversion d'une lecture coupée net. Vrai si Jellyfin l'a prise.
pub async fn free_leftover(context: &CoreContext) -> bool {
    // Pas encore connecté : la trace attend le lancement d'après.
    let Some(here) = base_url(context).filter(|_| context.session.current().is_some()) else {
        return false;
    };
    let Some(text) = context.services.store.get(KEY).await.ok().flatten() else {
        return false;
    };
    let left = serde_json::from_str::<Leftover>(&text)
        .ok()
        .filter(|left| left.base_url == here);
    let freed = match left {
        Some(left) => kill_transcode(context, Some(&left.play_session_id)).await,
        None => false,
    };
    let _ = context.services.store.remove(KEY).await;
    freed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_trace_reads_the_one_of_the_app_before() {
        let text = r#"{"playSessionId":"abc","baseUrl":"https://tentacle.test/api/jellyfin"}"#;
        let left: Leftover = serde_json::from_str(text).expect("la trace de la 1.40");
        assert_eq!(left.play_session_id, "abc");
        assert_eq!(serde_json::to_string(&left).expect("la même forme"), text);
    }
}
