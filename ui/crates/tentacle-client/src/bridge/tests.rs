use std::rc::Rc;

use tentacle_core::host::{DeviceInfo, HostBridge, HostRequest, HostResult, Platform, TextCollation};

use super::{AppBridge, MemoryStore, PlainCollator, ranks_by};

fn bridge(vault: bool) -> AppBridge {
    AppBridge {
        storage: Rc::new(MemoryStore::default()),
        vault: vault.then(|| Rc::new(MemoryStore::default()) as Rc<dyn super::KeyValue>),
        device: DeviceInfo {
            platform: Platform::Desktop,
            device_name: "Desktop".to_owned(),
            client_name: "Tentacle TV - Desktop".to_owned(),
            app_version: "0.0.0".to_owned(),
        },
        collator: Rc::new(PlainCollator),
    }
}

fn call(bridge: &AppBridge, request: HostRequest) -> HostResult {
    // Le pont répond sans rien attendre : un exécuteur minimal suffit.
    let mut future = Box::pin(bridge.call(request));
    let waker = std::task::Waker::noop();
    let mut context = std::task::Context::from_waker(waker);
    match future.as_mut().poll(&mut context) {
        std::task::Poll::Ready(result) => result,
        std::task::Poll::Pending => panic!("le pont ne doit jamais attendre"),
    }
}

#[test]
fn le_stockage_rend_ce_qu_on_y_a_mis() {
    let bridge = bridge(false);
    let key = "tentacle_test".to_owned();
    let set = HostRequest::StorageSet {
        key: key.clone(),
        value: "1".to_owned(),
    };
    assert_eq!(call(&bridge, set), HostResult::Done);
    let read = call(&bridge, HostRequest::StorageGet { key: key.clone() });
    assert_eq!(
        read,
        HostResult::Value {
            value: Some("1".to_owned())
        }
    );
    assert_eq!(
        call(&bridge, HostRequest::StorageRemove { key: key.clone() }),
        HostResult::Done
    );
    let read = call(&bridge, HostRequest::StorageGet { key });
    assert_eq!(read, HostResult::Value { value: None });
}

#[test]
fn sans_coffre_le_moteur_l_entend() {
    let refused = call(&bridge(false), HostRequest::VaultGet { key: "k".to_owned() });
    assert_eq!(
        refused,
        HostResult::Failed {
            code: "unsupported".to_owned()
        }
    );
    let read = call(&bridge(true), HostRequest::VaultGet { key: "k".to_owned() });
    assert_eq!(read, HostResult::Value { value: None });
}

#[test]
fn le_rang_egal_pour_des_cles_egales() {
    let keys: Vec<String> = ["b", "a", "B", "a"].iter().map(|k| (*k).to_owned()).collect();
    assert_eq!(
        ranks_by(&keys, |a, b| a.to_lowercase().cmp(&b.to_lowercase())),
        vec![1, 0, 1, 0]
    );
}

#[test]
fn les_nombres_se_comparent_en_nombres() {
    let keys: Vec<String> = ["Épisode 10", "Épisode 2", "épisode 2"]
        .iter()
        .map(|k| (*k).to_owned())
        .collect();
    let collation = TextCollation::default().base().numeric();
    let ranks = call(&bridge(false), HostRequest::Collate { keys, collation });
    assert_eq!(ranks, HostResult::Ranks { ranks: vec![1, 0, 0] });
}
