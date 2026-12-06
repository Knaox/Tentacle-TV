//! Ce que la mise à jour FERME avant de prendre l'écran (l'obligatoire) ou de relancer l'app (le
//! bouton) — demande du 05/12 : « la mise à jour obligatoire doit quitter la lecture en cours
//! proprement, sinon la lecture continue en arrière-plan ; elle doit également désactiver le PiP ».
//!
//! Rien n'est réécrit ici, tout passe par les portes existantes :
//! - le lecteur ET sa fenêtre PiP (ancrée ou détachée) : la porte de sortie des zones qui jouent
//!   (`playback::close_for_exit`, celle de `exit.rs`) — la dernière position et l'arrêt partent au
//!   moteur, la fenêtre PiP part avec la lecture ;
//! - une page qui joue (le lecteur, une bande-annonce, Octave et sa musique) : on la QUITTE — Octave
//!   vide sa file en quittant ses pages, une bande-annonce s'arrête avec sa route ;
//! - Watch Together : l'appareil QUITTE la séance (`SessionLeave`). Tranché le 06/12 : l'app ne peut
//!   plus lire tant qu'elle n'est pas à jour, et un membre resté dans le groupe y ferait attendre les
//!   autres (barrière de reprise) jusqu'à ce que son canal tombe. Il la rejoindra après la relance.
//!
//! La RÈGLE (`settle`) est pure et testée ; le reste l'applique.

use std::time::{Duration, Instant};

use gpui::{App, AsyncApp};
use tentacle_client::{Client, WatchTogetherAnswer, WatchTogetherIntent};
use tentacle_gpui_kit::{playback, route};

/// Le plus long que la relance attend la sortie de la séance de Watch Together.
const LEAVE_GROUP_WAIT: Duration = Duration::from_millis(2000);
/// Le plus long qu'elle attend les derniers rapports de la lecture (la même borne que `exit.rs`).
const LAST_WORDS: Duration = Duration::from_millis(2500);
const POLL: Duration = Duration::from_millis(15);

/// Ce que la mise à jour trouve : la page affichée, une musique d'Octave qui joue, une séance.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Scene<'a> {
    pub path: &'a str,
    pub music: bool,
    pub in_group: bool,
}

/// La page à quitter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Page {
    Stay,
    /// Revenir d'où l'on venait (la fiche d'un titre lu) ; l'accueil s'il n'y a rien, ou si l'on
    /// retombe sur une page qui joue.
    Back,
    /// L'accueil (Octave : ses pages se suivent, revenir en arrière y laisserait la musique).
    Home,
}

/// Ce qu'il faut fermer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Settle {
    /// Le lecteur et sa fenêtre PiP : TOUJOURS demandé — le PiP joue depuis n'importe quelle page,
    /// et la porte ne fait rien quand rien ne joue.
    pub close_players: bool,
    pub page: Page,
    pub leave_group: bool,
}

fn octave(path: &str) -> bool {
    path == "/octave" || path.starts_with("/octave/")
}

/// Une page qui JOUE quelque chose tant qu'elle est affichée (`/dev/lecture` : la mire du menu de
/// débogage, jouée par le vrai lecteur hors de la scène).
pub(crate) fn plays(path: &str) -> bool {
    path.starts_with("/watch/")
        || path == "/trailer"
        || path.starts_with("/trailer/")
        || path == "/dev/lecture"
        || octave(path)
}

/// LA RÈGLE : ce que la mise à jour ferme, selon ce qu'elle trouve.
pub(crate) fn settle(scene: Scene<'_>) -> Settle {
    let page = match scene.path {
        path if octave(path) => Page::Home,
        path if plays(path) => Page::Back,
        // Une musique qui joue hors d'Octave (elle s'arrête en quittant ses pages) : l'accueil aussi.
        _ if scene.music => Page::Home,
        _ => Page::Stay,
    };
    Settle {
        close_players: true,
        page,
        leave_group: scene.in_group,
    }
}

/// Ferme TOUT DE SUITE ce qui joue (lecteur, PiP, page qui joue) — sans rien attendre. Hors du rendu
/// (`cx.defer` depuis la couche) : la navigation et la scène du lecteur se mettent à jour ici.
pub(crate) fn close_now(cx: &mut App) {
    let path = route::current(cx).path.clone();
    let plan = settle(Scene {
        path: &path,
        music: playback::music_playing(),
        in_group: false,
    });
    if plan.close_players {
        playback::close_for_exit(cx);
    }
    match plan.page {
        Page::Stay => {}
        Page::Back if route::back(cx) && !plays(&route::current(cx).path) => {}
        Page::Back | Page::Home => route::replace("/", cx),
    }
    eprintln!("[update] lecture fermée avant la mise à jour ({:?})", plan.page);
}

/// L'appareil quitte la séance de Watch Together, s'il en a une. Vrai : il l'a quittée.
pub(crate) async fn leave_group(client: &Client) -> bool {
    let in_group = matches!(
        client.ask(WatchTogetherIntent::SessionView).await,
        Ok(WatchTogetherAnswer::SessionView(view)) if view.is_in_group
    );
    let plan = settle(Scene {
        path: "",
        music: false,
        in_group,
    });
    if !plan.leave_group {
        return false;
    }
    let left = client.ask(WatchTogetherIntent::SessionLeave).await.is_ok();
    eprintln!("[update] séance de Watch Together quittée : {left}");
    left
}

/// L'écran obligatoire paraît : tout se ferme, la séance se quitte (en tâche, sans attendre).
pub(crate) fn on_block(client: Client, cx: &mut App) {
    cx.defer(close_now);
    cx.spawn(async move |_| {
        leave_group(&client).await;
    })
    .detach();
}

/// Avant que l'app ne se remplace et ne se relance : tout se ferme, la séance se quitte, et les
/// derniers rapports de la lecture sont ATTENDUS (bornés : serveur muet, on relance quand même).
pub(crate) async fn before_restart(client: &Client, cx: &mut AsyncApp) {
    cx.update(close_now);
    let timer = cx.background_executor().clone();
    smol::future::or(
        async {
            leave_group(client).await;
        },
        async {
            timer.timer(LEAVE_GROUP_WAIT).await;
        },
    )
    .await;
    let asked = Instant::now();
    while playback::has_last_words() && asked.elapsed() < LAST_WORDS {
        timer.timer(POLL).await;
    }
}

#[cfg(test)]
#[path = "settle_tests.rs"]
mod tests;
