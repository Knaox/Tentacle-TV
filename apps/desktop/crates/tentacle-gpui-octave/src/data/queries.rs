//! Les demandes que PLUSIEURS endroits font sous la même clé du cache des réponses : la vue qui les
//! montre, et la préparation d'Octave au repos (`prepare.rs`, F-8) qui les demande d'avance. Une clé,
//! un type, une fraîcheur — écrits UNE fois : une préparation rangée sous une autre clé ne servirait
//! à personne, et la vue attendrait le réseau au premier clic.

use std::time::Duration;

use tentacle_client::Client;
use tentacle_gpui_kit::engine::{Mirror, QueryKey, Refused};

use super::extension::{self, Mood};
use super::models::Playlist;
use super::music::{self, Home};

/// La fraîcheur de l'accueil et des playlists (le `staleTime` de `useMusicHome`, `useMusicPlaylists`).
pub const FRESH: Duration = Duration::from_secs(60);

/// L'accueil d'Octave (`views/home.rs`).
pub fn home_key() -> QueryKey {
    QueryKey::new("octave.home", &())
}

pub async fn home(client: Client) -> Result<Home, Refused> {
    let raw = music::home_raw(&client).await.map_err(Refused::new)?;
    // L-7 : la réponse fraîche est gardée telle quelle pour le prochain lancement (le moteur refuse celle
    // d'un appareil hors ligne : la musique gardée n'est pas le dernier contenu du serveur).
    let _ = client
        .ask(tentacle_client::SessionIntent::MirrorWrite {
            slot: HOME_SLOT.to_owned(),
            body: raw.to_string(),
        })
        .await;
    Ok(music::home_of(&raw))
}

/// Le nom de l'accueil d'Octave au miroir du lancement (liste fermée du moteur).
const HOME_SLOT: &str = "octave.home";

/// L'accueil d'Octave au MIROIR DU LANCEMENT (L-7) : relu au lancement depuis la réponse brute gardée par
/// `home` (qui l'écrit elle-même : préparation au repos comprise) — d'où un encodage vide ici.
pub fn home_mirror() -> Mirror<Home> {
    Mirror {
        slot: HOME_SLOT.to_owned(),
        encode: |_| None,
        decode: |text| {
            serde_json::from_str::<serde_json::Value>(text)
                .ok()
                .map(|raw| music::home_of(&raw))
        },
    }
}

/// Les ambiances de l'extension de musique (`views/home.rs`), dans la langue de l'interface : cinq minutes
/// (`staleTime` de `useMusicMoods`). Aucune sans extension qui les sert — et alors aucune requête.
pub const MOODS_FRESH: Duration = Duration::from_secs(300);

/// `settled` : les capacités du serveur sont lues. Avant, le moteur ne connaît pas encore l'extension de musique
/// (`music_extension` : « aucune ») — un « aucune ambiance » demandé alors ne vaut rien, et ne doit pas rester en
/// cache sous la clé de la séance posée (lancement directement sur Octave : l'étagère manquait).
pub fn moods_key(lang: &str, settled: bool) -> QueryKey {
    QueryKey::new("octave.moods", &(lang, settled))
}

/// Les capacités du serveur de la séance sont-elles lues ?
pub fn session_settled(cx: &gpui::App) -> bool {
    tentacle_gpui_kit::session::features(cx).is_some_and(|view| view.settled)
}

pub async fn moods(client: Client, lang: &'static str) -> Result<Vec<Mood>, Refused> {
    extension::moods(client, lang.to_owned()).await
}

/// Les playlists du rail (`shell/mod.rs`).
pub fn playlists_key() -> QueryKey {
    QueryKey::new("octave.playlists", &())
}

pub async fn playlists(client: Client) -> Result<Vec<Playlist>, Refused> {
    music::playlists(client).await.map_err(Refused::new)
}
