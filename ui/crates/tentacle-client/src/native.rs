//! Le BUREAU : le moteur en processus, sur le fil de l'interface, avec
//! l'hôte natif (reqwest, tokio, UDP) et les services de plateforme du
//! bureau. Le fil doit avoir un environnement tokio ENTRÉ.

use std::rc::Rc;

use tentacle_core::host::Spawner;

use crate::bridge::AppBridge;
use crate::{Client, Refused};

/// Démarre le moteur. `spawner` lance ses tâches de fond sur le fil de
/// l'interface (Dioxus) ; `bridge` : stockage, coffre, identité du bureau.
pub fn start(config_json: &str, spawner: Rc<dyn Spawner>, bridge: AppBridge) -> Result<Client, Refused> {
    let host = tentacle_core_native::host(spawner, Some(Rc::new(bridge)));
    crate::local::start(config_json, host)
}

/// Comme [`start`], SANS la sonde du réseau local (la découverte UDP des serveurs) : le
/// moteur la dit alors absente, comme sur le web. Pour un lancement de banc en arrière-plan :
/// une sonde ouvre un port d'écoute, et le pare-feu de macOS demande alors à l'écran si un
/// binaire qu'il ne connaît pas (chaque construction de développement) peut recevoir des
/// connexions — une alerte au premier plan, par-dessus le travail de l'utilisateur.
pub fn start_without_lan_probe(
    config_json: &str,
    spawner: Rc<dyn Spawner>,
    bridge: AppBridge,
) -> Result<Client, Refused> {
    let mut host = tentacle_core_native::host(spawner, Some(Rc::new(bridge)));
    host.datagrams = None;
    crate::local::start(config_json, host)
}
