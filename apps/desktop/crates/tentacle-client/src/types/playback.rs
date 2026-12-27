//! Domaine `playback` : la lecture.

pub use tentacle_core::playback::{PlaybackAnswer, PlaybackEvent, PlaybackIntent};

// Les modèles et intentions de la zone « lecture » (écrans : tentacle-screens-lecture).
pub use tentacle_core::playback::address::MediaImageRequest;
// Les bornes de « avant la fin » (Réglages › Lecture › « D'un épisode à l'autre »).
pub use tentacle_core::playback::intents::address::PlaybackTrickplayFrame;
pub use tentacle_core::playback::intents::address::{PlaybackAddressAnswer, PlaybackAddressIntent};
pub use tentacle_core::playback::intents::bitrate::{PlaybackBitrateAnswer, PlaybackBitrateIntent};
pub use tentacle_core::playback::intents::open::{PlaybackOpenAnswer, PlaybackOpenIntent};
pub use tentacle_core::playback::intents::outage::{PlaybackOutageAnswer, PlaybackOutageIntent};
pub use tentacle_core::playback::intents::overlay::{PlaybackOverlayAnswer, PlaybackOverlayIntent};
pub use tentacle_core::playback::intents::quality::{PlaybackQualityAnswer, PlaybackQualityIntent};
pub use tentacle_core::playback::intents::recovery::{
    PlaybackRecoveryAnswer, PlaybackRecoveryIntent, StillWatchingStep, StillWatchingStepKind,
};
pub use tentacle_core::playback::intents::reports::{PlaybackReportsAnswer, PlaybackReportsIntent};
pub use tentacle_core::playback::intents::segments_load::{PlaybackSegmentsLoadAnswer, PlaybackSegmentsLoadIntent};
pub use tentacle_core::playback::intents::session::{PlaybackSessionAnswer, PlaybackSessionIntent};
pub use tentacle_core::playback::intents::still_watching::{
    PlaybackStillWatchingAnswer, PlaybackStillWatchingIntent, StillWatchingChoices,
};
pub use tentacle_core::playback::intents::watch::{PlaybackWatchAnswer, PlaybackWatchIntent};
pub use tentacle_core::playback::open::{
    PlaybackMode, PlaybackOpenFailure, PlaybackOpenInput, PlaybackOpenOutcome, PlaybackOpening, PlaybackTransport,
    PlaybackVerdict,
};
pub use tentacle_core::playback::overlay::{
    PlaybackOverlayEffect, PlaybackOverlayFacts, PlaybackOverlayGesture, PlaybackOverlayView,
};
pub use tentacle_core::playback::profile::{
    BrowserProbeAnswers, BrowserProbeQuestion, BrowserProbeVia, PlaybackProfileRequest, WebProfileOptions,
};
pub use tentacle_core::playback::quality::{
    QualityDrop, QualityDropCap, QualityDropInput, QualityDropNoticeInput, QualityDropNoticeView, QualityDropText,
    QualityKey, QualityMediaItem, QualityMediaSource, QualityPreset, SourceQuality, SourceResolution,
};
pub use tentacle_core::playback::recovery::{
    OutageGateAction, OutageNoticeModel, PlaybackJellyfinHealthState, PlaybackOutageGateStep, PlaybackOutagePhase,
};
pub use tentacle_core::playback::segments::PlaybackSegmentsResponse;
pub use tentacle_core::playback::segments::{
    BEFORE_END_MAX_RULES, NEXT_BEFORE_END_PERCENT_MAX, NEXT_BEFORE_END_PERCENT_MIN, NEXT_BEFORE_END_SECONDS_MAX,
    NEXT_BEFORE_END_SECONDS_MIN,
};
pub use tentacle_core::playback::segments::{PlayerOverlay, SkipLabelKey};
// La SÉANCE de lecture : ce que le lecteur reçoit, ce qu'il dit, ce que l'écran montre.
pub use tentacle_core::playback::session::{
    PlayerAudioPick, PlayerDevice, PlayerExit, PlayerFacts, PlayerFault, PlayerGesture, PlayerKept, PlayerListedTrack,
    PlayerLoad, PlayerNeighbours, PlayerNotice, PlayerOpening, PlayerOrder, PlayerPhase, PlayerPresence, PlayerQuality,
    PlayerReport, PlayerSample, PlayerSessionNews, PlayerSessionState, PlayerSetup, PlayerStreamKind, PlayerSubtitle,
    PlayerSubtitleFile, PlayerTarget, PlayerTrackWords, PlayerTracks,
};
pub use tentacle_core::playback::still_watching::{
    PlaybackStillWatchingBeat, StillWatchingPhase, StillWatchingSession,
};
pub use tentacle_core::playback::still_watching::{PlaybackStillWatchingView, StillWatchingChoice};
pub use tentacle_core::playback::tracking::TrackingPlaybackProps;
pub use tentacle_core::playback::trickplay::TrickplaySelection;
pub use tentacle_core::playback::watch::{
    EpisodesPanel as PlaybackEpisodesPanel, EpisodesRow as PlaybackEpisodesRow,
    EpisodesSeason as PlaybackEpisodesSeason, WatchChapter as PlaybackWatchChapter,
    WatchEpisode as PlaybackWatchEpisode, WatchItem as PlaybackWatchItem, WatchTrack as PlaybackWatchTrack,
};
// ── lecteur : la ligne d'une piste dans le panneau (le nom, puis la langue et le codec).
pub use tentacle_core::playback::tracks::TrackLine as PlaybackTrackLine;
// Les pistes d'un titre GARDÉ d'après la préférence du compte (retours du 05/12).
pub use tentacle_core::playback::tracks::{LocalSubtitlePick, LocalTrack, LocalTrackPick};
// ── lecteur : les pistes du lecteur natif (mpv) — choix audio et sous-titres sans renégocier.
pub use tentacle_core::playback::intents::tracks::{PlaybackTracksAnswer, PlaybackTracksIntent};
pub use tentacle_core::playback::tracks::native::{
    AudioSwitch, NativeOpenTracks, NativeSubFormat, NativeTrack, SourceTrack, SubtitleSwitch,
};
// ── lecteur : les témoins éphémères (badge central, pilule de saut).
pub use tentacle_core::playback::overlay::flash::{FlashInput, FlashKind, FlashState, FlashStep};
// Le message d'une page qui n'a pas pu s'afficher (`PageProblem`) : la règle commune des échecs.
pub use tentacle_core::playback::js_number::js_number_string;
pub use tentacle_core::playback::problems::{
    ProblemActionKey, ProblemAvailability, ProblemIcon, ProblemModel, ProblemValue, detail_text,
    page_problem_of_refusal, problem_copy_text,
};
