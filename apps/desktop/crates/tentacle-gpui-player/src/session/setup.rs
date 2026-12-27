//! Ce que le bureau dit au moteur en ouvrant une séance : son lecteur (libmpv, qui lit tout), les mots de sa langue, et
//! les titres de la soirée s'il y en a une.

use tentacle_client::{
    PlaybackWatchEpisode, PlayerDevice, PlayerNeighbours, PlayerSetup, PlayerTarget, PlayerTrackWords,
};
use tentacle_gpui_kit::playback::evening::{self, EveningTitle};
use tentacle_gpui_kit::{i18n, t};

use crate::stage::WatchTarget;

/// « Tentacle desktop 1.60.0 » — pour les détails transmis à l'administrateur.
const APP: &str = concat!("Tentacle desktop ", env!("TENTACLE_DESKTOP_VERSION"));

/// Les rapports de lecture sont-ils RETENUS ? Banc dans les conditions de Damien (profil COPIÉ du sien, ses données) :
/// aucun rapport ne part — un début de lecture remet « vu » à faux et compte une lecture chez Jellyfin. Jamais hors de
/// la fonction `bench`.
fn reports_held() -> bool {
    cfg!(feature = "bench") && std::env::var_os("TENTACLE_BENCH_NO_REPORTS").is_some()
}

pub(super) fn setup() -> PlayerSetup {
    if reports_held() {
        eprintln!("[lecteur] banc : rapport de lecture retenu (TENTACLE_BENCH_NO_REPORTS)");
    }
    PlayerSetup {
        device: PlayerDevice::Desktop,
        app: APP.to_owned(),
        locale: i18n::current_lang().code().to_owned(),
        words: PlayerTrackWords {
            default: t!("player:panels.trackDefault"),
            forced: t!("player:panels.trackForced"),
            external: t!("player:panels.trackExternal"),
            fallback: t!("player:trackFallback", index = "{{index}}"),
        },
        checks_stream: true,
        // Le lecteur du bureau n'a jamais suivi les réglages de lecture du compte (audit K-19, D1).
        account_passages: false,
        // La salle est au moteur : il la lit sur place.
        in_room: false,
        hold_reports: reports_held(),
    }
}

pub(super) fn target_of(target: &WatchTarget) -> PlayerTarget {
    PlayerTarget {
        from_server: false,
        item_id: target.item_id.clone(),
        version: target.version.clone(),
        start_seconds: target.start,
    }
}

fn episode(title: EveningTitle) -> PlaybackWatchEpisode {
    PlaybackWatchEpisode {
        item_id: title.item_id,
        title: match title.series {
            Some(series) => format!("{series} · {}", title.name),
            None => title.name,
        },
        image_url: title.image,
        description: None,
    }
}

/// LA SOIRÉE (« Lancer la soirée », Ma liste) : un titre qui en est a pour voisins ceux de la liste, à la place des
/// épisodes. La carte « À suivre », les touches N et P et le PiP n'en savent rien : ils lisent `next_episode`.
pub(super) fn neighbours(item_id: &str) -> Option<PlayerNeighbours> {
    let (previous, next) = (evening::before(item_id), evening::after(item_id));
    (previous.is_some() || next.is_some()).then(|| PlayerNeighbours {
        previous: previous.map(episode),
        next: next.map(episode),
    })
}

/// Bancs : l'essai des Réglages (« Essayer »), la question « Vous regardez encore ? » au bout de quelques secondes.
#[cfg(feature = "bench")]
pub(super) fn arm_still_trial(client: &tentacle_client::Client, cx: &gpui::App) {
    use tentacle_client::{PlaybackIntent, PlaybackStillWatchingIntent as Still};
    if std::env::var_os("TENTACLE_BENCH_STILL_TRIAL").is_none() {
        return;
    }
    let client = client.clone();
    let arm = async move {
        for step in [Still::SyncStillWatching { force: None }, Still::ArmStillWatchingTrial] {
            let _ = client.ask(PlaybackIntent::StillWatching(Box::new(step))).await;
        }
    };
    cx.foreground_executor().spawn(arm).detach();
}
