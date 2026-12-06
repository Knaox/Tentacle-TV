//! LES PISTES D'UN TITRE GARDÉ selon la préférence du compte (retours du 05/12, demande 3 : « il
//! faut que ce soit aussi le cas en mode hors ligne »). Le fichier s'ouvrait sur ses pistes par
//! défaut, sans sous-titre ; la préférence n'y entrait jamais. Dès que le lecteur a listé les
//! pistes du fichier, le MOTEUR dit lesquelles la préférence choisit (`localTracks` : la copie de
//! l'appareil — gestes faits hors ligne compris —, puis la règle de toute ouverture sur les pistes
//! du fichier et les sous-titres gardés à côté) ; rien n'est renvoyé au lecteur si c'est déjà la
//! bonne (un `aid` / `sid` reposé vide le cache de mpv).

use std::rc::Rc;
use std::time::Duration;

use gpui::Context;
use tentacle_client::{
    AccountsAnswer, AccountsIntent, LibraryPrefsAnswer, LibraryPrefsIntent, LocalSubtitlePick, LocalTrack,
    LocalTrackPick, OfflineLocalSource,
};

use crate::contract::{PlayerTrack, PlayerTrackId, SubtitleChoice};

use super::watch::WatchSession;

/// La liste des pistes arrive avec le fichier : on l'attend au plus ce temps-là.
const LIST_STEP: Duration = Duration::from_millis(50);
const LIST_STEPS: u32 = 200;

/// Les pistes INTERNES au fichier (un sous-titre gardé à côté se choisit par son nom).
fn listed(tracks: &[PlayerTrack]) -> Vec<LocalTrack> {
    tracks
        .iter()
        .filter(|track| track.external_key.is_none())
        .map(|track| LocalTrack {
            id: track.id.0.clone(),
            lang: track.language.clone(),
            title: track.title.clone(),
            forced: track.forced,
            default: track.default,
        })
        .collect()
}

/// Le sous-titre à montrer ; `None` : rien à changer.
fn subtitle_choice(pick: &LocalSubtitlePick, source: &OfflineLocalSource) -> Option<SubtitleChoice> {
    match pick {
        LocalSubtitlePick::Keep => None,
        LocalSubtitlePick::Off => Some(SubtitleChoice::Off),
        LocalSubtitlePick::Native { id } => Some(SubtitleChoice::Embedded(PlayerTrackId(id.clone()))),
        // La clé que `load_local` donne au side-car (son rang parmi ceux du titre).
        LocalSubtitlePick::SideCar { file_name } => source
            .subtitle_files
            .iter()
            .position(|file| &file.file_name == file_name)
            .map(|rank| SubtitleChoice::External(format!("local-{rank}"))),
    }
}

impl WatchSession {
    /// Une fois la liste des pistes connue, celles que la préférence choisit (titre gardé).
    pub(super) fn settle_local_tracks(
        &mut self,
        item_id: String,
        source: Rc<OfflineLocalSource>,
        cx: &mut Context<Self>,
    ) {
        let (client, player) = (self.client.clone(), self.player.clone());
        let load_id = player.read(cx).state().load_id;
        cx.spawn(async move |_, cx| {
            for _ in 0..LIST_STEPS {
                let (current, known) = player.read_with(cx, |p, _| {
                    let state = p.state();
                    (state.load_id, state.started || !state.audio_tracks.is_empty())
                });
                if current != load_id {
                    return;
                }
                if known {
                    break;
                }
                cx.background_executor().timer(LIST_STEP).await;
            }
            let state = player.read_with(cx, |p, _| p.state().clone());
            if state.load_id != load_id {
                return;
            }
            let intent = LibraryPrefsIntent::LocalTracks {
                item_id,
                series_id: source.series_id.clone(),
                library_id: source.library_id.clone(),
                audio: listed(&state.audio_tracks),
                subtitles: listed(&state.subtitle_tracks),
                side_cars: source
                    .subtitle_files
                    .iter()
                    .map(|file| file.file_name.clone())
                    .collect(),
            };
            let pick: LocalTrackPick = match client.ask(AccountsIntent::LibraryPrefs(intent)).await {
                Ok(AccountsAnswer::LibraryPrefs(LibraryPrefsAnswer::LocalTracks(pick))) => pick,
                _ => return,
            };
            log::info!("[hors ligne] pistes du titre gardé selon la préférence : {pick:?}");
            player.update(cx, |p, _| {
                if p.state().load_id != load_id {
                    return;
                }
                if let Some(id) = pick.audio.map(PlayerTrackId)
                    && p.state().current_audio.as_ref() != Some(&id)
                {
                    p.select_audio(id);
                }
                if let Some(choice) = subtitle_choice(&pick.subtitle, &source)
                    && p.state().current_subtitle != choice
                {
                    p.select_subtitle(choice);
                }
            });
        })
        .detach();
    }
}

#[cfg(test)]
mod tests {
    use tentacle_client::{LocalSubtitlePick, OfflineLocalSource};

    use super::subtitle_choice;
    use crate::contract::{PlayerTrackId, SubtitleChoice};

    fn source() -> OfflineLocalSource {
        serde_json::from_value(serde_json::json!({
            "fileId": 1, "variant": "original", "absolutePath": "/x/e.mkv",
            "subtitleFiles": [
                { "absolutePath": "/x/subs/3-fre.srt", "fileName": "3-fre.srt" },
                { "absolutePath": "/x/subs/7-ger.srt", "fileName": "7-ger.srt" }
            ],
            "positionTicks": 0, "played": false, "autoDeleteAfterWatch": false, "autoDeleteDelayMinutes": 0,
            "deleteScheduledAt": null, "title": "Mire", "seriesName": null, "runtimeTicks": null,
            "indexNumber": null, "parentIndexNumber": null, "libraryId": "biblio", "seriesId": null,
            "audioStreamIndex": null
        }))
        .expect("une source")
    }

    #[test]
    fn le_choix_du_moteur_devient_celui_du_lecteur() {
        let source = source();
        // Un sous-titre gardé à côté : la clé que `load_local` lui a donnée (son rang).
        let side_car = LocalSubtitlePick::SideCar {
            file_name: "7-ger.srt".into(),
        };
        assert_eq!(
            subtitle_choice(&side_car, &source),
            Some(SubtitleChoice::External("local-1".into()))
        );
        let native = LocalSubtitlePick::Native { id: "3".into() };
        assert_eq!(
            subtitle_choice(&native, &source),
            Some(SubtitleChoice::Embedded(PlayerTrackId("3".into())))
        );
        assert_eq!(
            subtitle_choice(&LocalSubtitlePick::Off, &source),
            Some(SubtitleChoice::Off)
        );
        // Rien à changer, ou un fichier qui n'est plus là : le lecteur garde son choix.
        assert_eq!(subtitle_choice(&LocalSubtitlePick::Keep, &source), None);
        let gone = LocalSubtitlePick::SideCar {
            file_name: "9-spa.srt".into(),
        };
        assert_eq!(subtitle_choice(&gone, &source), None);
    }
}
