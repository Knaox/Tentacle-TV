//! Le LANCEMENT en Octave — `OctaveEntry.tsx`, `octaveStartup.ts` : à l'ouverture, l'application arrive dans
//! Octave quand le réglage « Au démarrage, ouvrir » le demande (`tentacle_octave_startup` : « octave », ou
//! « last » et l'on était dans Octave en quittant — `tentacle_octave_mode`) ET que la séance a de la musique ;
//! sinon dans Tentacle, sans erreur. Le moteur décide (`modeLaunch`, `modePage`) ; la coquille (zone `ecrans`)
//! appelle `arrival` au lancement et `note_route` à chaque page affichée.
//!
//! Le miroir de disponibilité de CEF (`tentacle_octave_launch`, tenu par `prepare.rs`) : quand il dit Octave
//! disponible pour la séance, l'arrivée se fait AVANT la première image, sans le serveur (L-7, vague 4L) ; la
//! réponse du serveur ne fait ensuite revenir dans Tentacle que sur une absence établie (`confirm`). Sans
//! miroir, l'arrivée attend la musique de la séance (le moteur attend la configuration du serveur).

use std::future::Future;
use std::pin::Pin;

use gpui::{App, Task};
use serde_json::json;
use tentacle_client::MusicCall;
use tentacle_gpui_kit::{device, engine, session};

use crate::data::{door, music};
use crate::paths;

/// Le mode où l'on était en quittant : « 1 » dans Octave, absente sinon. Clé d'appareil : ne se renomme jamais.
const MODE_KEY: &str = "tentacle_octave_mode";

/// Où l'application arrive à l'ouverture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Arrival {
    /// L'adresse d'Octave à ouvrir (son accueil : `modePage` › `resumePath`), la musique dite par le serveur.
    Octave(String),
    /// La même, sur la foi du MIROIR du lancement (le serveur n'a pas encore répondu : `confirm`).
    OctaveFromMirror(String),
    Tentacle,
}

/// L'identité de la séance gardée (`octaveOwner` : `<serveur>|<compte>`).
fn owner(cx: &App) -> Option<String> {
    let view = session::view(cx)?;
    Some(format!("{}|{}", view.server_url, view.user_id))
}

fn now_ms() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0.0, |elapsed| elapsed.as_millis() as f64)
}

/// Où arriver : Octave si le réglage le veut et que la séance a de la musique ; Tentacle sinon (pas de séance,
/// moteur absent, refus, musique absente).
///
/// L-7 (vague 4L, « au démarrage, pas de temps de chargement ») : quand le MIROIR du lancement dit Octave
/// disponible pour cette séance (`modeLaunch` › `landing` : « octave », la règle du moteur), l'arrivée ne pose
/// plus la question au serveur — tout se lit dans le moteur, et le futur est prêt dès son premier appel : la
/// coquille arrive dans Octave AVANT la première image (`octave_launch.rs`), plus 270 ms d'accueil de Tentacle
/// puis le saut. La réponse du serveur vient ensuite (`confirm`) ; sans miroir (`pending`), on l'attend comme
/// avant (D-48 : le moteur attend la configuration du serveur).
pub fn arrival(cx: &mut App) -> Pin<Box<dyn Future<Output = Arrival>>> {
    if !engine::is_installed(cx) {
        return Box::pin(std::future::ready(Arrival::Tentacle));
    }
    let client = engine::client(cx);
    let owner = owner(cx);
    Box::pin(async move {
        let unknown = json!({ "available": false, "settled": false });
        let launch = door::ask(
            &client,
            json!({ "type": "modeLaunch", "owner": owner, "fresh": unknown }),
        )
        .await;
        let Ok(told) = launch else { return Arrival::Tentacle };
        if told["wantsOctave"] != true {
            return Arrival::Tentacle;
        }
        let mirrored = told["landing"] == "octave";
        if !mirrored {
            // La musique de la séance (avec serveur, le moteur attend sa configuration : D-48).
            let available = music::music(&client, MusicCall::Status)
                .await
                .is_ok_and(|status| status["available"] == true);
            if !available {
                return Arrival::Tentacle;
            }
        }
        let page = door::ask(&client, json!({ "type": "modePage", "owner": owner, "now": now_ms() })).await;
        let path = page
            .ok()
            .and_then(|told| told["resumePath"].as_str().map(str::to_owned))
            .filter(|path| is_octave(path))
            .unwrap_or_else(|| paths::HOME.to_owned());
        if mirrored {
            Arrival::OctaveFromMirror(path)
        } else {
            Arrival::Octave(path)
        }
    })
}

/// Après une arrivée sur la foi du miroir : la séance a-t-elle TOUJOURS de la musique ? `false` seulement sur
/// une absence ÉTABLIE par le serveur (`available: false` dans une réponse) — une panne ou le hors ligne gardent
/// Octave (la musique gardée s'y lit).
pub fn confirm(cx: &mut App) -> Task<bool> {
    if !engine::is_installed(cx) {
        return Task::ready(true);
    }
    let client = engine::client(cx);
    cx.spawn(async move |_| match music::music(&client, MusicCall::Status).await {
        Ok(status) => status["available"] != false,
        Err(_) => true,
    })
}

fn is_octave(path: &str) -> bool {
    path == paths::HOME || path.starts_with("/octave/")
}

/// Le mode après cette page (`tentaclePageEndsMode`) : allumé dans Octave, éteint sur une page de Tentacle
/// hors accueil, inchangé sur l'accueil (`None`).
fn mode_after(route: &str) -> Option<bool> {
    let path = route.split(['?', '#']).next().unwrap_or(route);
    if is_octave(path) {
        Some(true)
    } else if path == "/" || path.is_empty() {
        None
    } else {
        Some(false)
    }
}

/// Une page s'affiche : le mode gardé pour le prochain lancement suit (« last »).
pub fn note_route(route: &str, cx: &App) {
    let on = device::get(MODE_KEY, cx).as_deref() == Some("1");
    match mode_after(route) {
        Some(true) if !on => device::set(MODE_KEY, "1", cx),
        Some(false) if on => device::remove(MODE_KEY, cx),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::mode_after;

    #[test]
    fn le_mode_suit_la_page_affichee() {
        assert_eq!(mode_after("/octave"), Some(true));
        assert_eq!(mode_after("/octave/album/a?x=1"), Some(true));
        assert_eq!(mode_after("/"), None);
        assert_eq!(mode_after("/library/films"), Some(false));
        assert_eq!(mode_after("/octavex"), Some(false));
    }
}
