//! L'image entière d'un personnage, servie par le serveur Tentacle (`/avatars/<id>.webp`) : le recours d'une app qui ne sait pas
//! lire celle qu'elle embarque. Un serveur qui n'a pas le fichier peut répondre 200 avec la page de son site : ce n'est pas une
//! image, c'est un refus.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::catalog::AVATAR_CHARACTERS;
use crate::accounts::direct::base64_encode;
use crate::context::CoreContext;
use crate::door::Refusal;
use crate::host::HttpRequest;

const UNREADABLE: Refusal = Refusal("photo_unreadable");

/// Une image prête à partir.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct AvatarPicture {
    /// En base64.
    pub image: String,
    pub content_type: String,
}

pub async fn served_character(context: &CoreContext, id: &str) -> Result<AvatarPicture, Refusal> {
    if !AVATAR_CHARACTERS.iter().any(|character| character.id == id) {
        return Err(Refusal("not_found"));
    }
    let session = context.session.current().ok_or(Refusal("no_session"))?;
    let server = session.server.as_ref().ok_or(Refusal("no_server"))?;
    let url = format!("{}/avatars/{id}.webp", server.server_url.trim_end_matches('/'));
    let answer = context.host.http.send(HttpRequest::get(url)).await;
    let answer = answer.map_err(|error| Refusal(error.code()))?;
    let content_type = answer.header("content-type").unwrap_or_default();
    let content_type = content_type
        .split(';')
        .next()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    if !answer.is_success() || answer.body.is_empty() || !content_type.starts_with("image/") {
        return Err(UNREADABLE);
    }
    Ok(AvatarPicture {
        image: base64_encode(&answer.body),
        content_type,
    })
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use crate::host::HttpResponse;
    use crate::host::testing::TestHost;

    fn ask(content_type: &'static str, body: &'static [u8]) -> Value {
        let host = TestHost::with_server_session();
        host.http.handle(move |request| {
            request.url.ends_with("/avatars/huit.webp").then(|| {
                let headers = vec![("Content-Type".to_owned(), content_type.to_owned())];
                Ok(HttpResponse {
                    status: 200,
                    headers,
                    body: body.to_vec(),
                })
            })
        });
        host.ask(json!({ "domain": "accounts", "type": "avatarServed", "id": "huit" }))
    }

    #[test]
    fn the_picture_comes_from_the_server_and_a_web_page_is_not_one() {
        let picture = ask("image/webp; charset=binary", b"RIFF");
        assert_eq!(
            picture["data"],
            json!({ "image": "UklGRg==", "contentType": "image/webp" }),
            "{picture}"
        );
        assert_eq!(ask("text/html", b"<html>")["code"], "photo_unreadable");
        assert_eq!(ask("image/webp", b"")["code"], "photo_unreadable");
    }
}
