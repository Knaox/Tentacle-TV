//! LE SILENCE du mode hors ligne MANUEL (I-11) : le transport de l'hôte, enveloppé une fois à la
//! naissance du contexte, ne laisse plus RIEN partir quand l'utilisateur a choisi le hors ligne —
//! aucune requête (rapport de lecture, PlaybackInfo, image, sonde), aucune socket. Chaque refus est
//! immédiat (`Unreachable`, sans attendre un délai) et compté (`NetPolicy::held_count`).
//!
//! Le hors ligne AUTOMATIQUE (serveur injoignable) n'est pas un silence : la sonde doit continuer
//! pour voir le retour du serveur. Ce que les domaines demandent alors est servi depuis le gardé ou
//! refusé aussitôt, par les clients Jellyfin et Tentacle (`offline::local_server`).

use std::rc::Rc;

use async_trait::async_trait;

use super::policy::NetPolicy;
use crate::host::{
    HttpRequest, HttpResponse, HttpTransport, Socket, SocketConnector, SocketError, SocketRequest, TransportError,
};

/// Le transport HTTP de l'hôte, qui se tait en mode manuel.
pub struct SilencedHttp {
    pub inner: Rc<dyn HttpTransport>,
    pub net: NetPolicy,
}

#[async_trait(?Send)]
impl HttpTransport for SilencedHttp {
    async fn send(&self, request: HttpRequest) -> Result<HttpResponse, TransportError> {
        if self.net.is_silenced() {
            self.net.count_held();
            return Err(TransportError::Unreachable);
        }
        self.inner.send(request).await
    }
}

/// Les sockets de l'hôte : aucune ne s'ouvre en mode manuel.
pub struct SilencedSockets {
    pub inner: Rc<dyn SocketConnector>,
    pub net: NetPolicy,
}

#[async_trait(?Send)]
impl SocketConnector for SilencedSockets {
    fn sends_headers(&self) -> bool {
        self.inner.sends_headers()
    }

    async fn connect(&self, request: SocketRequest) -> Result<Rc<dyn Socket>, SocketError> {
        if self.net.is_silenced() {
            self.net.count_held();
            return Err(SocketError::Unreachable);
        }
        self.inner.connect(request).await
    }
}
