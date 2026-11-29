//! BANC seulement (`hooks::bench_var`, jamais lu par une version livrée) : forcer un vrai manque de
//! données sur CE lecteur, pour mesurer ce que la salle en fait (« tampon forcé » de la vague 4F).
//!
//! `TENTACLE_WT_BENCH_KNOB=<fichier>` : quand ce fichier paraît, la commande de mpv qu'il contient
//! (`drop-buffers` : la réserve est jetée, mpv relit le réseau — que le banc retient) est passée
//! au lecteur, et le fichier est retiré. Une commande par fichier, sans adresse ni secret.

use gpui::Context;

use super::super::PlayerStage;

/// Les commandes permises au banc (liste fermée).
const ALLOWED: &[&str] = &["drop-buffers"];

impl PlayerStage {
    pub(super) fn wt_bench_knob(&mut self, cx: &mut Context<Self>) {
        let Some(path) = crate::hooks::bench_var("TENTACLE_WT_BENCH_KNOB") else {
            return;
        };
        let Ok(text) = std::fs::read_to_string(&path) else {
            return;
        };
        let _ = std::fs::remove_file(&path);
        let command = text.trim();
        if let (Some(playing), true) = (&self.playing, ALLOWED.contains(&command)) {
            playing.player.read(cx).mpv_command(&[command]);
        }
    }
}
