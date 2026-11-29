//! Ce que la scène fait après CHAQUE pas du lecteur : la session média du système, l'avis de baisse
//! de qualité, les échecs, la panne de Jellyfin, Watch Together — et ce que le lecteur a pris de
//! l'appareil : le décodeur réellement employé (gardé pour Réglages), la plage du contenu (le HDR
//! automatique, `crate::hdr`).

use gpui::Context;

use super::PlayerStage;

impl PlayerStage {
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
