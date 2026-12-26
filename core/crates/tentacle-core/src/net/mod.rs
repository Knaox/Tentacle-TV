//! Le RÉSEAU du cœur, au-dessus du transport de l'hôte : la politique
//! (`policy`), l'échelle de reprises (`retry`) et la fabrication des adresses
//! (`url`). Le client Jellyfin (`jellyfin::client`) et le client du serveur
//! Tentacle (`session::tentacle`) passent tous deux par ici.

mod coalesce;
mod policy;
mod retry;
mod silence;
mod throttle;
mod url;

pub use policy::{DEFAULT_REQUEST_TIMEOUT_MS, NetPolicy, RefusedResponse, Upstream};
pub use retry::{RetryPlan, send_with_plan, send_with_retry};
pub use silence::{SilencedHttp, SilencedSockets};
pub use throttle::REFUSAL_RATE_LIMITED;
pub(crate) use throttle::{admitted, replays};
pub use url::{build_url, normalize_base_url, query_string};
