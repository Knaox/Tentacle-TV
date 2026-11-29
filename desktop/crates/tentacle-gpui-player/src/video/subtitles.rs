//! Les SOUS-TITRES du lecteur : une piste du fichier se pose par son `sid` ; un fichier à part
//! (ASS ou SRT servi par Jellyfin) se charge dans mpv au moment où on le choisit — une seule
//! fois par ouverture — et mpv le sélectionne en le chargeant.

use crate::contract::{PlayerTrackId, SubtitleChoice};

use super::inner::Inner;
use super::load;

impl Inner {
    /// Charge (une fois) le sous-titre à part `key`, sélectionné dès qu'il est là.
    pub(crate) fn add_external(&mut self, key: &str) {
        if self.added.iter().any(|added| added == key) {
            return;
        }
        let Some(step) = self
            .request
            .as_ref()
            .and_then(|request| load::subtitle_add(request, key))
        else {
            return;
        };
        self.added.push(key.to_owned());
        self.run(&[step]);
    }

    /// Montre un sous-titre : la piste du fichier, le fichier à part (chargé au besoin), ou rien.
    pub(crate) fn select_subtitle(&mut self, choice: &SubtitleChoice) {
        let sid = match choice {
            SubtitleChoice::Off => Some("no".to_owned()),
            SubtitleChoice::Embedded(id) => Some(id.0.clone()),
            SubtitleChoice::External(key) => {
                let loaded = self
                    .shadow
                    .subtitle_tracks
                    .iter()
                    .find(|track| track.external_key.as_deref() == Some(key.as_str()))
                    .map(|track| track.id.0.clone());
                if loaded.is_none() {
                    self.add_external(key);
                }
                loaded
            }
        };
        // Rien n'est renvoyé si c'est déjà la piste montrée : un `sid` reposé fait jeter à mpv
        // tout son cache (mpv#8422).
        if let (Some(core), Some(sid)) = (&self.core, sid)
            && self.shown_sid().as_deref() != Some(sid.as_str())
        {
            core.set("sid", &sid);
        }
    }

    /// Le sous-titre montré, par son `sid` BRUT (un fichier à part n'a de clé que dans SON
    /// ouverture) : ce qui se garde d'un fichier au suivant.
    pub(crate) fn shown_subtitle(&self) -> SubtitleChoice {
        match self.shown_sid().as_deref() {
            None | Some("no") => SubtitleChoice::Off,
            Some(id) => SubtitleChoice::Embedded(PlayerTrackId(id.to_owned())),
        }
    }

    /// Le `sid` que mpv montre, d'après ce qu'il a dit (`no` : aucun).
    fn shown_sid(&self) -> Option<String> {
        match &self.shadow.current_subtitle {
            SubtitleChoice::Off => Some("no".to_owned()),
            SubtitleChoice::Embedded(id) => Some(id.0.clone()),
            SubtitleChoice::External(key) => self
                .shadow
                .subtitle_tracks
                .iter()
                .find(|track| track.external_key.as_deref() == Some(key.as_str()))
                .map(|track| track.id.0.clone()),
        }
    }
}
