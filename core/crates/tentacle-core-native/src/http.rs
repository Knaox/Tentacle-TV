//! Le réseau de l'hôte natif : reqwest sur rustls, certificats vérifiés par
//! le magasin de la plateforme.

use std::cell::OnceCell;
use std::error::Error;
use std::time::Duration;

use async_trait::async_trait;
use tentacle_core::host::{HttpMethod, HttpRequest, HttpResponse, HttpTransport, TransportError};

/// Au-delà, une réponse n'est plus lue : un faux serveur (ou un serveur détourné) ne fait pas
/// grossir la mémoire de l'app sans borne. Large exprès — les plus grosses réponses du cœur
/// (une page de bibliothèque, le témoin de débit, une image) pèsent quelques Mio, et les
/// transferts hors ligne passent par leur propre pilote, jamais par ici.
pub const MAX_RESPONSE_BYTES: usize = 64 * 1024 * 1024;

pub struct ReqwestTransport {
    /// Bâtis à la première requête : démarrer le cœur ne touche pas au réseau.
    client: OnceCell<Option<reqwest::Client>>,
    /// Le même, sans suivre les redirections (`HttpRequest::follow_redirects`).
    no_redirect: OnceCell<Option<reqwest::Client>>,
    /// La taille au-delà de laquelle un corps de réponse est refusé.
    response_limit: usize,
}

impl ReqwestTransport {
    pub fn new() -> Self {
        Self::with_response_limit(MAX_RESPONSE_BYTES)
    }

    fn with_response_limit(response_limit: usize) -> Self {
        Self {
            client: OnceCell::new(),
            no_redirect: OnceCell::new(),
            response_limit,
        }
    }

    fn client(&self, follow_redirects: bool) -> Result<&reqwest::Client, TransportError> {
        let cell = if follow_redirects {
            &self.client
        } else {
            &self.no_redirect
        };
        cell.get_or_init(|| build_client(follow_redirects))
            .as_ref()
            .ok_or(TransportError::Other)
    }
}

fn build_client(follow_redirects: bool) -> Option<reqwest::Client> {
    // Un fournisseur déjà posé (un autre composant du processus) est gardé.
    let _ = crate::tls_provider::ring_provider().install_default();
    let builder = reqwest::Client::builder().connect_timeout(Duration::from_secs(10));
    let mut builder = crate::tls_provider::bench_authority(builder);
    if !follow_redirects {
        // La 3xx revient telle quelle : l'appelant revalide l'adresse suivante.
        builder = builder.redirect(reqwest::redirect::Policy::none());
    }
    builder.build().ok()
}

#[async_trait(?Send)]
impl HttpTransport for ReqwestTransport {
    async fn send(&self, request: HttpRequest) -> Result<HttpResponse, TransportError> {
        let method = match request.method {
            HttpMethod::Get => reqwest::Method::GET,
            HttpMethod::Head => reqwest::Method::HEAD,
            HttpMethod::Post => reqwest::Method::POST,
            HttpMethod::Put => reqwest::Method::PUT,
            HttpMethod::Patch => reqwest::Method::PATCH,
            HttpMethod::Delete => reqwest::Method::DELETE,
        };
        let mut span = crate::trace::Span::start(method.as_str(), &request.url);
        let mut builder = self
            .client(request.follow_redirects)?
            .request(method, &request.url)
            .timeout(Duration::from_millis(u64::from(request.timeout_ms)));
        for (name, value) in request.headers {
            builder = builder.header(name, value);
        }
        if let Some(body) = request.body {
            builder = builder.body(body);
        }
        let response = match builder.send().await {
            Ok(response) => response,
            Err(error) => {
                if let Some(span) = span {
                    span.done(None);
                }
                return Err(classify(&error));
            }
        };
        let status = response.status().as_u16();
        if let Some(span) = &mut span {
            span.headers(status, &format!("{:?}", response.version()));
        }
        let headers = response
            .headers()
            .iter()
            .filter_map(|(name, value)| Some((name.as_str().to_owned(), value.to_str().ok()?.to_owned())))
            .collect();
        let body = read_body(response, self.response_limit, request.max_response_bytes).await;
        if let Some(span) = span {
            span.done(body.as_ref().ok().map(Vec::len));
        }
        Ok(HttpResponse {
            status,
            headers,
            body: body?,
        })
    }
}

/// Lit le corps, morceau par morceau, et renonce dès qu'il dépasse `limit` — sur ce que le
/// serveur ANNONCE d'abord (`Content-Length`), puis sur ce qu'il envoie vraiment. La borne propre
/// à la requête (`own`, plus serrée) rend `TooLarge` : l'appelant sait que c'est SA borne.
async fn read_body(
    mut response: reqwest::Response,
    limit: usize,
    own: Option<usize>,
) -> Result<Vec<u8>, TransportError> {
    let (limit, refusal) = match own {
        Some(own) if own < limit => (own, TransportError::TooLarge),
        _ => (limit, TransportError::Other),
    };
    if response
        .content_length()
        .is_some_and(|announced| announced > limit as u64)
    {
        return Err(refusal);
    }
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|error| classify(&error))? {
        if body.len() + chunk.len() > limit {
            return Err(refusal);
        }
        body.extend_from_slice(&chunk);
    }
    Ok(body)
}

/// Range l'erreur de la pile dans la liste fermée du cœur. Son message ne
/// remonte jamais : il peut porter une adresse.
pub(crate) fn classify(error: &reqwest::Error) -> TransportError {
    if error.is_timeout() {
        return TransportError::Timeout;
    }
    if error.is_builder() {
        return TransportError::InvalidRequest;
    }
    if caused_by_tls(error) {
        return TransportError::Tls;
    }
    if error.is_connect() {
        return TransportError::Unreachable;
    }
    TransportError::Other
}

/// Un refus de certificat se cache au fond de la chaîne des causes — et, là, DANS une `io::Error` : sa `source()` saute ce
/// qu'elle enveloppe (elle rend la cause de l'erreur enveloppée, pas l'erreur), il faut l'ouvrir par `get_ref`.
fn caused_by_tls(error: &(dyn Error + 'static)) -> bool {
    let mut cause = error.source();
    while let Some(current) = cause {
        if current.downcast_ref::<rustls::Error>().is_some() {
            return true;
        }
        cause = match current
            .downcast_ref::<std::io::Error>()
            .and_then(std::io::Error::get_ref)
        {
            Some(wrapped) => Some(wrapped),
            None => current.source(),
        };
    }
    false
}

#[cfg(test)]
mod tests {
    use tentacle_core::host::{HttpRequest, HttpTransport, TransportError};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    use super::{ReqwestTransport, caused_by_tls};

    /// La chaîne telle que la pile la rend : une erreur de connexion, une `io::Error`, et la raison dedans.
    #[derive(Debug)]
    struct Connecting(std::io::Error);
    impl std::fmt::Display for Connecting {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("connexion")
        }
    }
    impl std::error::Error for Connecting {
        fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
            Some(&self.0)
        }
    }

    #[test]
    fn a_refused_certificate_is_found_inside_an_io_error() {
        let refused = rustls::Error::InvalidCertificate(rustls::CertificateError::UnknownIssuer);
        let wrapped = std::io::Error::new(std::io::ErrorKind::InvalidData, refused);
        assert!(caused_by_tls(&Connecting(wrapped)));
        assert!(!caused_by_tls(&Connecting(
            std::io::ErrorKind::ConnectionRefused.into()
        )));
    }

    /// Un serveur d'une ligne : `/annonce` dit un corps énorme, `/flot` envoie plus qu'il ne dit
    /// (sans `Content-Length`), le reste répond petit.
    async fn serve(listener: TcpListener) {
        loop {
            let Ok((mut stream, _)) = listener.accept().await else {
                return;
            };
            let mut buffer = [0_u8; 2048];
            let read = stream.read(&mut buffer).await.unwrap_or(0);
            let request = String::from_utf8_lossy(&buffer[..read]).into_owned();
            if request.starts_with("GET /annonce") {
                let _ = stream
                    .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 999999999\r\nConnection: close\r\n\r\n")
                    .await;
            } else if request.starts_with("GET /flot") {
                let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nConnection: close\r\n\r\n").await;
                let _ = stream.write_all(&[b'x'; 4096]).await;
            } else {
                let _ = stream
                    .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 5\r\nConnection: close\r\n\r\npetit")
                    .await;
            }
        }
    }

    #[test]
    fn un_corps_trop_gros_est_refuse_annonce_ou_non() {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("tokio");
        runtime.block_on(async {
            let listener = TcpListener::bind("127.0.0.1:0").await.expect("port local");
            let address = listener.local_addr().expect("adresse locale");
            tokio::spawn(serve(listener));
            let transport = ReqwestTransport::with_response_limit(1024);
            let get = |path: &str| transport.send(HttpRequest::get(format!("http://{address}{path}")));

            let small = get("/petit").await.expect("un petit corps passe");
            assert_eq!(small.body, b"petit");
            // Annoncé trop gros : refusé sans rien lire.
            assert_eq!(get("/annonce").await.err(), Some(TransportError::Other));
            // Pas annoncé, mais le flot dépasse : refusé en cours de lecture.
            assert_eq!(get("/flot").await.err(), Some(TransportError::Other));
        });
    }

    /// S-16 : la borne d'UNE requête arrête la lecture avant la borne générale, et le dit.
    #[test]
    fn la_borne_d_une_requete_arrete_la_lecture_avant_la_borne_generale() {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("tokio");
        runtime.block_on(async {
            let listener = TcpListener::bind("127.0.0.1:0").await.expect("port local");
            let address = listener.local_addr().expect("adresse locale");
            tokio::spawn(serve(listener));
            let transport = ReqwestTransport::with_response_limit(1024 * 1024);
            let get = |path: &str, own: usize| {
                transport.send(HttpRequest::get(format!("http://{address}{path}")).max_response(own))
            };

            assert_eq!(get("/petit", 5).await.expect("pile à la borne").body, b"petit");
            assert_eq!(get("/petit", 4).await.err(), Some(TransportError::TooLarge));
            // 4 096 octets sans annonce, sous la borne générale : c'est la borne de la requête qui coupe.
            assert_eq!(get("/flot", 1024).await.err(), Some(TransportError::TooLarge));
            assert_eq!(get("/flot", 8192).await.expect("sous sa borne").body.len(), 4096);
            // Une borne plus LARGE que la générale ne l'élargit pas.
            let narrow = ReqwestTransport::with_response_limit(1024);
            let over = narrow.send(HttpRequest::get(format!("http://{address}/flot")).max_response(8192));
            assert_eq!(over.await.err(), Some(TransportError::Other));
        });
    }
}
