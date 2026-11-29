//! Les FORMATS que toutes les apps partagent (`tentacle_core::text`, audit H-10 de la vague 4H) :
//! une vue les appelle au lieu de les recopier.

pub use tentacle_core::text::calendar::{CivilTime, civil_from_days, civil_time, days_from_civil};
pub use tentacle_core::text::clock::{UNKNOWN_CLOCK, media_clock, media_clock_ms};
pub use tentacle_core::text::when::{WhenStyle, format_day_text, format_when, month_long, month_short};
