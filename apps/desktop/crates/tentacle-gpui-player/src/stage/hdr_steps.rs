//! Ce que la scène fait après CHAQUE pas du lecteur : la session média du système, l'avis de baisse
//! de qualité, les échecs, la panne de Jellyfin, Watch Together — et ce que le lecteur a pris de
//! l'appareil : le décodeur réellement employé (gardé pour Réglages), la plage du contenu (le HDR
//! automatique, `crate::hdr`).

use gpui::{App, Context, Entity};
use tentacle_gpui_kit::route::{self, Chrome};

use super::{GlobalStage, PlayerStage};
use crate::video::Player;

impl PlayerStage {
    /// Menu de débogage : le lecteur de la scène quand elle est À L'ÉCRAN — une lecture en cours,
    /// l'adresse sur la scène (pas réduite en incrustation : la page parcourue n'est pas « la vidéo »).
    pub(crate) fn on_screen_player(cx: &App) -> Option<Entity<Player>> {
        let stage = cx.try_global::<GlobalStage>()?.0.read(cx);
        let playing = stage.playing.as_ref()?;
        (route::chrome(cx) == Chrome::Stage && !stage.in_pip()).then(|| playing.player.clone())
    }

    pub(super) fn after_player_step(&mut self, cx: &mut Context<Self>) {
        self.sync_system_media(cx);
        self.check_quality_drop(cx);
        self.watch_failures(cx);
        self.watch_outage(cx);
        self.watch_wt(cx);
        self.watch_device(cx);
    }

    /// Le décodeur pris et la plage du contenu, dès que mpv les dit.
    fn watch_device(&mut self, cx: &mut Context<Self>) {
        let Some(playing) = &self.playing else { return };
        let player = playing.player.read(cx);
        let Some(video) = player.state().video.as_ref() else {
            return;
        };
        if player.state().started
            && let Some(decoder) = video.decoder.as_deref()
        {
            crate::hardware_decoding::remember_active_decoder(decoder, cx);
        }
        if let Some(gamma) = video.source.transfer.as_deref() {
            crate::hdr::evaluate(gamma, player);
        }
    }
}
