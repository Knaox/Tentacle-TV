//! La doublure du service UDP de l'hôte : le test pose les réponses que « le
//! réseau » rendra, et relit ce qui a été diffusé.
//!
//! ```ignore
//! host.datagrams.reply("10.0.0.5", br#"{"Address":"http://10.0.0.5:8096","Id":"a","Name":"Salon"}"#);
//! host.datagrams.fail();          // l'hôte ne sait pas diffuser
//! ```

use std::cell::{Cell, RefCell};

use async_trait::async_trait;

use crate::host::{Datagram, DatagramProbe, TransportError};

/// Ce qui a été diffusé : le port et le message.
pub type Broadcast = (u16, Vec<u8>);

#[derive(Default)]
pub struct FakeDatagrams {
    replies: RefCell<Vec<Datagram>>,
    sent: RefCell<Vec<Broadcast>>,
    failing: Cell<bool>,
    local_address: RefCell<Option<String>>,
}

impl FakeDatagrams {
    /// Une réponse que le réseau rendra à la prochaine diffusion.
    pub fn reply(&self, from: &str, payload: &[u8]) {
        self.replies.borrow_mut().push(Datagram {
            from: from.to_owned(),
            payload: payload.to_vec(),
        });
    }

    /// La diffusion échoue (pas de réseau, droit refusé).
    pub fn fail(&self) {
        self.failing.set(true);
    }

    /// L'appareil est sur ce réseau (« 192.168.1.23 »).
    pub fn set_local_address(&self, address: &str) {
        *self.local_address.borrow_mut() = Some(address.to_owned());
    }

    /// Ce qui a été diffusé, dans l'ordre.
    pub fn sent(&self) -> Vec<Broadcast> {
        self.sent.borrow().clone()
    }
}

#[async_trait(?Send)]
impl DatagramProbe for FakeDatagrams {
    async fn broadcast(
        &self,
        port: u16,
        payload: &[u8],
        _listen_ms: u32,
        max_replies: usize,
    ) -> Result<Vec<Datagram>, TransportError> {
        self.sent.borrow_mut().push((port, payload.to_vec()));
        if self.failing.get() {
            return Err(TransportError::Unreachable);
        }
        Ok(self.replies.borrow().iter().take(max_replies).cloned().collect())
    }

    fn local_address(&self) -> Option<String> {
        self.local_address.borrow().clone()
    }
}
