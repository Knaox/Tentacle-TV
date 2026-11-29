//! Le RÉSEAU que le moteur demande et que le cœur fait LUI-MÊME, par le
//! transport du socle : la liste des segments d'un allégé pris en direct, et
//! les appels au mieux (arrêt d'un transcodage, abandon d'une préparation).
//!
//! Le MÉDIA n'est pas ici : il reste tiré par le pilote natif (`transfer`).
//! Les adresses et les en-têtes viennent du moteur, tels quels — le jeton est
//! dans les en-têtes, jamais dans l'adresse, et rien n'est journalisé.
//!
//! Tout part en tâche de fond : l'intention qui a fait avancer le moteur a
//! déjà répondu, et l'état du domaine n'est plus emprunté.

use super::step::step;
use crate::context::CoreContext;
use crate::host::{HttpMethod, HttpRequest};
use crate::offline::engine::attempt_playlist::PlaylistAnswer;
use crate::offline::engine::transfer::HostCall;

fn request(context: &CoreContext, method: HttpMethod, url: &str, headers: Vec<(String, String)>) -> HttpRequest {
    let mut request = HttpRequest::new(method, url).timeout(context.net.request_timeout_ms());
    for (name, value) in headers {
        request = request.header(name, value);
    }
    request
}

/// Un `DELETE` au mieux : ni réponse attendue, ni reprise. Sans lui, un
/// transcodage abandonné continue de tourner chez Jellyfin.
pub(super) fn call(context: &CoreContext, call: HostCall) {
    let background = context.clone();
    context.tasks.spawn(async move {
        let request = request(&background, HttpMethod::Delete, &call.url, call.headers);
        let _ = background.host.http.send(request).await;
    });
}

/// Demande la liste des segments, puis la rapporte au moteur (`on_playlist`),
/// qui remettra la première pièce au pilote.
pub(super) fn playlist(context: &CoreContext, file_id: i64, url: String, headers: Vec<(String, String)>) {
    let background = context.clone();
    context.tasks.spawn(async move {
        let request = request(&background, HttpMethod::Get, &url, headers);
        let answer = match background.host.http.send(request).await {
            Ok(response) if response.is_success() => {
                PlaylistAnswer::Body(String::from_utf8_lossy(&response.body).into_owned())
            }
            Ok(response) => PlaylistAnswer::Status(i64::from(response.status)),
            Err(_) => PlaylistAnswer::Unreachable,
        };
        // Le moteur a pu être fermé pendant la demande : la réponse se perd,
        // et la prochaine ouverture remettra le fichier en file.
        let _ = step(&background, |opened, now_ms| {
            Ok(((), opened.engine.on_playlist(file_id, &url, answer, now_ms)?))
        });
    });
}
