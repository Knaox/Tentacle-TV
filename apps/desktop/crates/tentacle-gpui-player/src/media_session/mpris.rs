//! Linux : MPRIS sur le bus de session (M-9, vague 4M) — ce que KDE Plasma, GNOME et
//! `playerctl` lisent : les touches média du clavier (Plasma les donne au lecteur MPRIS actif),
//! le widget « Lecteur multimédia », l'écran verrouillé. Nom `org.mpris.MediaPlayer2.tentacle`
//! (une seconde instance prend `…tentacle.instance<pid>`, comme le veut la spécification).
//!
//! Tout D-Bus vit sur UN fil à lui (zbus, `async-io`) : le moyeu lui envoie des mises à jour par
//! un canal et n'attend jamais le bus ; les méthodes appelées par le système (Play, Next, Seek…)
//! n'envoient que la commande sur le canal du moyeu. Pas de bus de session (un conteneur) : le
//! fil s'arrête et le dit au journal, l'app joue comme avant. Les touches de VOLUME restent au
//! système (elles ne passent pas par MPRIS).

use futures_channel::mpsc::{UnboundedReceiver, UnboundedSender, unbounded};
use futures_util::StreamExt as _;

use super::hub::Backend;
use super::mpris_iface::{PATH, Player, Root, Shown};
use super::{Command, Controls, Kind, NowPlaying, Playback};

/// Ce que le moyeu change, porté au fil du bus.
pub(super) enum Update {
    Active(bool),
    Now(NowPlaying),
    Playback(Playback),
    Controls(Controls),
    Artwork(String, Vec<u8>),
}

pub(super) struct MprisBackend {
    updates: UnboundedSender<Update>,
}

impl MprisBackend {
    pub(super) fn open(tx: UnboundedSender<Command>) -> Option<Self> {
        let (updates, rx) = unbounded();
        let spawned = std::thread::Builder::new()
            .name("mpris".into())
            .spawn(move || {
                if let Err(err) = zbus::block_on(serve(tx, rx)) {
                    log::warn!("MPRIS indisponible (touches média sans effet) : {err}");
                }
            });
        spawned.ok().map(|_| Self { updates })
    }

    fn send(&self, update: Update) {
        let _ = self.updates.unbounded_send(update);
    }
}

impl Backend for MprisBackend {
    fn activate(&mut self) {
        self.send(Update::Active(true));
    }

    fn deactivate(&mut self) {
        self.send(Update::Active(false));
    }

    fn set_now_playing(&mut self, _kind: Kind, now: &NowPlaying) {
        self.send(Update::Now(now.clone()));
    }

    fn set_playback(&mut self, playback: &Playback) {
        self.send(Update::Playback(*playback));
    }

    fn set_controls(&mut self, controls: &Controls) {
        self.send(Update::Controls(*controls));
    }

    fn set_artwork(&mut self, url: &str, bytes: &[u8]) {
        self.send(Update::Artwork(url.to_owned(), bytes.to_vec()));
    }
}

async fn connect(tx: &UnboundedSender<Command>) -> zbus::Result<zbus::Connection> {
    zbus::connection::Builder::session()?
        .serve_at(PATH, Root)?
        .serve_at(PATH, Player::new(tx.clone()))?
        .build()
        .await
}

/// Le nom n'est tenu QUE pendant une session : hors d'elle, Plasma ne voit plus de lecteur
/// Tentacle et rend les touches aux autres (Spotify, un navigateur).
async fn hold_name(connection: &zbus::Connection, held: &mut Option<String>, wanted: bool) {
    if wanted == held.is_some() {
        return;
    }
    if let Some(name) = held.take() {
        let _ = connection.release_name(name).await;
        return;
    }
    let base = "org.mpris.MediaPlayer2.tentacle";
    for name in [base.to_owned(), format!("{base}.instance{}", std::process::id())] {
        if connection.request_name(name.as_str()).await.is_ok() {
            *held = Some(name);
            return;
        }
    }
    log::warn!("MPRIS : aucun nom de lecteur libre sur le bus de session");
}

async fn serve(tx: UnboundedSender<Command>, mut rx: UnboundedReceiver<Update>) -> zbus::Result<()> {
    let connection = connect(&tx).await?;
    let player = connection.object_server().interface::<_, Player>(PATH).await?;
    let mut art = super::mpris_art::ArtFile::default();
    let mut held = None;
    while let Some(update) = rx.next().await {
        if let Update::Active(active) = &update {
            hold_name(&connection, &mut held, *active).await;
        }
        let emitter = player.signal_emitter();
        let mut iface = player.get_mut().await;
        let before = iface.shown.clone();
        let mut seeked = None;
        match update {
            Update::Active(active) => {
                // Hors session : plus rien à montrer, les touches vont au lecteur MPRIS suivant.
                iface.active = active;
                if !active {
                    iface.shown = Shown::default();
                    art.clear();
                }
            }
            Update::Now(now) => iface.set_now(now),
            Update::Playback(playback) => seeked = iface.set_playback(playback),
            Update::Controls(controls) => iface.shown.controls = controls,
            Update::Artwork(url, bytes) => {
                if iface.now_url() == Some(url.as_str()) {
                    iface.shown.art_url = art.write(&bytes);
                }
            }
        }
        let after = iface.shown.clone();
        if before.playback.status != after.playback.status {
            iface.playback_status_changed(emitter).await?;
        }
        if before.track != after.track
            || before.art_url != after.art_url
            || before.playback.duration_ms != after.playback.duration_ms
        {
            iface.metadata_changed(emitter).await?;
        }
        if before.playback.rate != after.playback.rate {
            iface.rate_changed(emitter).await?;
        }
        if before.controls != after.controls {
            iface.can_go_next_changed(emitter).await?;
            iface.can_go_previous_changed(emitter).await?;
            iface.can_seek_changed(emitter).await?;
        }
        if let Some(position_us) = seeked {
            Player::seeked(emitter, position_us).await?;
        }
    }
    Ok(())
}
