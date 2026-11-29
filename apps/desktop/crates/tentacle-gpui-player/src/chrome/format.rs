//! L'écriture d'une durée à l'écran : `m:ss`, ou `h:mm:ss` au-delà d'une heure. La règle est au
//! MOTEUR (`tentacle_core::text::clock` › `media_clock`, parité `playerControls/utils.ts`) — le
//! web, la TV et le mobile la partagent ; le lecteur l'appelle sous son nom d'ici (audit H-10).

pub use tentacle_client::media_clock as format_duration;
