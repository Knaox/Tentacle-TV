//! Les SOUS-TITRES : le texte d'une réplique découpé en segments stylés, la
//! lecture d'un WebVTT, la conversion d'un SRT, le nettoyage d'un WebVTT.
//!
//! Portage à l'identique de `packages/shared/src/subtitles/` : `tags.ts`
//! (`tags`, et ses motifs dans `tag_rules`), `vtt.ts` (`vtt`, et sa ligne de
//! temps dans `vtt_time`), `srt.ts` (`srt`), `sanitize.ts` (`sanitize`).
//! `js_number_parse` : `parseFloat`.

mod js_number_parse;
mod sanitize;
mod srt;
mod tag_rules;
mod tags;
mod vtt;
mod vtt_time;

pub use sanitize::sanitize_vtt;
pub use srt::srt_to_vtt;
pub use tags::{SubtitleAnchor, SubtitleSegment, TokenizedCueText, tokenize_cue_text};
pub use vtt::{SubtitleCue, cue_at, cue_index_at, parse_vtt_cues};

#[cfg(test)]
mod tests;
