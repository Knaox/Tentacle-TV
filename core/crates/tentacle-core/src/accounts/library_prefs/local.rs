//! LES PISTES D'UN TITRE GARDÉ d'après la copie de l'appareil (retours du 05/12, demande 3) : un
//! fichier gardé se lit sans demander au serveur — en ligne comme hors ligne, comme la référence
//! (`useLocalPlaybackTracks`) —, la préférence se prend donc dans la copie (`pick`), gestes faits
//! hors ligne compris, puis la règle de toute ouverture choisit dans ce que le lecteur voit
//! (`playback::tracks::local_track_pick`).

use super::pick::{LocalTitle, local_pref_for};
use super::queue::effective;
use super::{legacy, store};
use crate::context::CoreContext;
use crate::playback::tracks::{LocalTrack, LocalTrackPick, TrackLibraryPreference, local_track_pick};

/// Le titre gardé : son identifiant, sa série (un épisode), sa bibliothèque si l'appareil la sait.
pub struct KeptTitle<'a> {
    pub item_id: &'a str,
    pub series_id: Option<&'a str>,
    pub library_id: Option<&'a str>,
}

/// Les pistes que la préférence choisit ; sans préférence (ni compte), le fichier garde les siennes.
pub async fn local_tracks(
    context: &CoreContext,
    title: KeptTitle<'_>,
    audio: &[LocalTrack],
    subtitles: &[LocalTrack],
    side_cars: &[String],
) -> LocalTrackPick {
    legacy::adopt(context).await;
    let copy = store::load(context).await.unwrap_or_default();
    let prefs = effective(&copy.photo, &copy.pending);
    let libraries: Vec<String> = copy.libraries.iter().map(|library| library.id.clone()).collect();
    let title = LocalTitle {
        item_id: title.item_id,
        series_id: title.series_id,
        library_id: title.library_id,
    };
    let pref = local_pref_for(&prefs, &copy.items, &libraries, title).map(|values| TrackLibraryPreference {
        id: None,
        jellyfin_user_id: String::new(),
        library_id: String::new(),
        audio_lang: values.audio_lang,
        subtitle_lang: values.subtitle_lang,
        subtitle_mode: Some(values.subtitle_mode),
    });
    local_track_pick(pref.as_ref(), audio, subtitles, side_cars)
}
