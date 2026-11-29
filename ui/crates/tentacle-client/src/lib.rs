//! La FAÇADE du moteur pour l'interface Dioxus (web et bureau).
//!
//! Une intention TYPÉE part, sa réponse TYPÉE revient ; les évènements du
//! moteur arrivent typés eux aussi. Les écrans ne voient que ceci :
//!
//! ```ignore
//! let client = use_client();
//! let answer = client.ask(SessionIntent::Current).await?; // → SessionAnswer
//! ```
//!
//! - `transport` : comment l'intention rejoint le moteur — en processus
//!   (`local` : le moteur sur le fil de l'interface, bureau et web), ou par
//!   le JSON seul (`json` : le moteur ailleurs — un Worker, un autre fil) ;
//! - `typed` : chaque intention de domaine connaît sa réponse ;
//! - `types` : les TYPES du moteur, réexportés domaine par domaine (jamais
//!   une règle : l'interface n'est qu'une vue, décision N1) ;
//! - `bridge` : les services de plateforme que le moteur demande à son hôte
//!   (stockage de l'app, coffre, identité de l'appareil, tri du texte).

pub mod bridge;
mod client;
mod error;
pub mod json;
mod local;
pub mod transport;
mod typed;
pub mod types;

#[cfg(not(target_arch = "wasm32"))]
pub mod native;
#[cfg(target_arch = "wasm32")]
pub mod web;

pub use client::{Client, EventStream};
pub use error::Refused;
pub use typed::DomainIntent;
pub use types::*;
