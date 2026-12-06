//! Les pièces communes des écrans d'AVANT connexion (`components/auth/` du web) : le cadre, le
//! champ, le bouton, l'alerte, la langue.
pub mod account_language;
mod alert;
mod button;
mod field;
mod language;
mod layout;
mod mascot;
mod secret;

pub use alert::{AlertTone, auth_alert};
pub use button::{AuthButton, AuthButtonKind, text_button};
pub use field::AuthField;
pub use language::{choose_language, push_pending_on_reconnect};
pub use layout::{AuthFrame, auth_layout};
pub use mascot::mascot;
pub use secret::Secret;
