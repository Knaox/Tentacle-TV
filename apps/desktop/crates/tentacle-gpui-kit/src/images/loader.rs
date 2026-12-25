//! Téléchargement et décodage d'une image, hors du fil de l'interface.
//!
//! - Six connexions au plus vers le serveur (ce que Chromium ouvre par hôte en
//!   HTTP/1.1) : une page d'affiches ne lance pas cent requêtes à la fois.
//! - Les octets ENCODÉS restent dans un petit cache (8 Mo, LRU) : revenir sur
//!   une page redécode sans retélécharger — le rôle du cache HTTP du web.
//! - Décodage au plus à la taille AFFICHÉE (`#gpui-decode=LxH`, en pixels
//!   physiques) : une image plus grande que sa boîte est réduite à la volée.

use std::sync::{Arc, Mutex};

use anyhow::{Context as _, Result, anyhow};
use gpui::RenderImage;
use image::Frame;
use image::imageops::FilterType;
use smallvec::SmallVec;

pub use super::cap::{DECODE_FRAGMENT, DecodeCap, split_decode_cap};
use super::diagnose;
use super::encoded::EncodedCache;
use super::gates::Gates;
use super::slots::{Slots, Ticket};

/// Connexions simultanées vers le serveur (Chromium : 6 par hôte).
const MAX_CONNECTIONS: usize = 6;
/// Dont, au plus, pour des images seulement À L'APPROCHE de l'écran TANT QU'une image à l'écran
/// charge (D-32, `slots.rs`) : la page qui arrive n'attend que celles qu'on VOIT. Une file unique,
/// premier venu premier servi, les faisait attendre derrière les affiches de bas de page et du
/// bout des rangées (72 à 86 à l'accueil) ; plus rien à l'écran, l'approche a toutes les places.
const NEAR_CONNECTIONS: usize = 2;
/// En HTTP/2, des demandes sur une seule connexion : une page d'affiches part d'un coup.
const MAX_STREAMS: usize = 24;
const NEAR_STREAMS: usize = 6;

/// Ce que le bureau annonce (le nom du client, comme la coquille CEF).
const USER_AGENT: &str = "Tentacle TV - Desktop";

/// Ce que le bureau demande : Jellyfin choisit le format sur cet en-tête — du WebP, comme pour le
/// web. Celui de Chromium (recopié jusqu'au 24/11) annonçait aussi `image/svg+xml` et `image/apng` :
/// un serveur qui négocie rendait un SVG, que ce bureau ne décodait pas (E-2). Il le rend maintenant
/// (`svg.rs`), mais ne le DEMANDE pas : Jellyfin réduit lui-même un logo SVG à la taille voulue.
const ACCEPT: &str = "image/webp,image/png,image/jpeg,image/*;q=0.8,*/*;q=0.5";

pub struct Loader {
    client: Option<reqwest::Client>,
    /// Les connexions, l'écran avant l'approche.
    pub(super) slots: Slots,
    pub(super) encoded: Mutex<EncodedCache>,
    /// Une seule demande à la fois par adresse.
    pub(super) gates: Gates,
}

impl Loader {
    pub fn new(encoded_budget: usize) -> Self {
        // Le reqwest du MOTEUR : rustls et la vérification du système, comme ses requêtes. Le
        // fournisseur cryptographique se pose AVANT tout client (le moteur pose le même ; sans
        // lui, reqwest panique à la construction). `ring` est obsolète depuis rustls 0.23.48 (pas
        // de post-quantique) mais pleinement pris en charge : le moteur fait le même choix
        // (`tentacle-core-native/src/tls_provider.rs`).
        #[allow(deprecated)]
        let _ = rustls::crypto::ring::default_provider().install_default();
        let client = reqwest::Client::builder()
            .pool_max_idle_per_host(MAX_CONNECTIONS)
            .timeout(std::time::Duration::from_secs(30))
            .user_agent(USER_AGENT);
        // Banc : HTTP/2 sans TLS (un mandataire local), que rien ne négocie autrement.
        let bench = |name: &str| std::env::var_os(name).is_some();
        let client = if bench("TENTACLE_BENCH_PORT") && bench("TENTACLE_BENCH_H2C") {
            client.http2_prior_knowledge()
        } else {
            client
        };
        let client = client.build().ok();
        Self {
            client,
            slots: Slots::new(MAX_CONNECTIONS, NEAR_CONNECTIONS),
            encoded: Mutex::new(EncodedCache::new(encoded_budget)),
            gates: Gates::default(),
        }
    }

    /// Octets encodés de l'image (cache, sinon réseau) puis décodage. Son billet dit si elle est à l'écran
    /// ou seulement à l'APPROCHE — elle passe alors après celles qu'on voit (`NEAR_CONNECTIONS`).
    pub(super) async fn load(self: Arc<Self>, uri: String, ticket: Arc<Ticket>) -> Result<Arc<RenderImage>> {
        // Déjà décodée à cette taille : relue du disque, ni réseau ni décodage (`spill.rs`, I-7).
        let (url, cap) = split_decode_cap(&uri);
        // Une image ENTIÈRE dit la peau de son film au passage (`theme::extract`) ; un flou, une
        // case de planche, non.
        let whole = cap.is_none_or(|cap| cap.blur == 0 && cap.saturate == 100 && cap.tile.is_none());
        if let Some(image) = super::spill::read(&uri).await {
            if whole {
                crate::theme::extract::learn(url, &image);
            }
            return Ok(image);
        }
        let mut span = super::trace::Span::start(url);
        let bytes = self.bytes_for(url.to_string(), &ticket).await?;
        super::trace::fetched(&mut span, bytes.len());
        let kept = bytes.clone();
        let _decoding = super::decodes::place(&bytes, !ticket.visible()).await;
        super::trace::decoding(&mut span);
        let address = url.to_owned();
        let decoded = smol::unblock(move || decode(&address, &bytes, cap)).await;
        super::trace::done(span);
        if let Ok(image) = &decoded {
            super::spill::write(&uri, image);
            if whole {
                crate::theme::extract::learn(url, image);
            }
        }
        decoded.map_err(|err| {
            // Des octets qui ne se décodent pas ne restent pas : le prochain essai les retélécharge.
            self.encoded.lock().unwrap().remove(url);
            super::kept::forget(url);
            diagnose::undecoded(url, &kept, err)
        })
    }

    /// Les octets ENCODÉS d'une adresse (sans marqueur) : le cache, sinon le réseau.
    pub(super) async fn bytes(&self, url: String) -> Result<Arc<[u8]>> {
        self.bytes_for(url, &Ticket::new(true)).await
    }

    pub(super) async fn bytes_for(&self, url: String, ticket: &Arc<Ticket>) -> Result<Arc<[u8]>> {
        if let Some(path) = super::local::path(&url) {
            let bytes = smol::unblock(move || std::fs::read(path))
                .await
                .context("fichier local")?;
            return Ok(bytes.into());
        }
        let cached = || self.encoded.lock().unwrap().get(&url);
        if let Some(bytes) = cached() {
            return Ok(bytes);
        }
        let gate = self.gates.of(&url);
        let _alone = gate.lock().await;
        if let Some(bytes) = cached() {
            return Ok(bytes);
        }
        // Déjà reçue un jour (`kept.rs`) : du disque, sans prendre une connexion ni attendre le serveur.
        if let Some(bytes) = super::kept::read(&url).await {
            self.encoded.lock().unwrap().insert(url, bytes.clone());
            return Ok(bytes);
        }
        let _slot = self.slots.acquire(ticket).await;
        let bytes: Arc<[u8]> = self.fetch(url.clone()).await?.into();
        super::kept::write(&url, &bytes);
        self.encoded.lock().unwrap().insert(url, bytes.clone());
        Ok(bytes)
    }

    /// Les octets de l'image, lus sur l'environnement tokio du moteur (reqwest y vit).
    pub(super) async fn fetch(&self, url: String) -> Result<Vec<u8>> {
        let client = self.client.clone().ok_or_else(|| anyhow!("client HTTP indisponible"))?;
        let handle = crate::runtime::handle().ok_or_else(|| anyhow!("environnement tokio absent"))?;
        // Sa source lue dans le chemin, jamais l'adresse (hôte, identifiants, jeton) : `diagnose.rs`.
        let label = diagnose::source(&url);
        let task = handle.spawn(async move {
            let response = client.get(&url).header("Accept", ACCEPT).send().await?;
            let shared = response.version() == reqwest::Version::HTTP_2;
            let response = response.error_for_status()?;
            let content_type = response
                .headers()
                .get(reqwest::header::CONTENT_TYPE)
                .and_then(|value| value.to_str().ok())
                .map(str::to_owned);
            Ok::<_, reqwest::Error>((response.bytes().await?.to_vec(), content_type, shared))
        });
        let answer = task.await;
        if let Ok(Ok((_, _, shared))) = &answer {
            let (total, near) = if *shared {
                (MAX_STREAMS, NEAR_STREAMS)
            } else {
                (MAX_CONNECTIONS, NEAR_CONNECTIONS)
            };
            self.slots.set_places(total, near);
        }
        match answer {
            Ok(Ok((bytes, ..))) if diagnose::decodable(&bytes) => Ok(bytes),
            // Une page d'erreur, un SVG, un corps vide… : refusé ICI, jamais gardé comme une image.
            Ok(Ok((bytes, content_type, _))) => Err(diagnose::unsupported(&label, content_type.as_deref(), &bytes)),
            Ok(Err(err)) => Err(anyhow!(
                "{label} : {}",
                err.status()
                    .map_or_else(|| "réseau".to_owned(), |s| format!("HTTP {}", s.as_u16()))
            )),
            Err(_) => Err(anyhow!("{label} : tâche interrompue")),
        }
    }

    pub fn encoded_bytes(&self) -> usize {
        self.encoded.lock().unwrap().total
    }
}

/// Décode en BGRA (le format des textures de GPUI), au plus à la taille de la
/// boîte — jamais d'agrandissement. `cover` : réduite pour la couvrir, puis
/// RECADRÉE au centre à ses proportions (les pixels hors boîte ne sont pas
/// gardés, et les coins arrondis tombent juste) ; `contain` : réduite pour y
/// tenir entière.
fn decode(url: &str, bytes: &[u8], cap: Option<DecodeCap>) -> Result<Arc<RenderImage>> {
    let mut image = if diagnose::sniff(bytes) == "SVG" {
        super::svg::rasterize(bytes, cap)?
    } else {
        image::load_from_memory(bytes).context("décodage")?.into_rgba8()
    };
    // Une planche de vignettes donne ses couleurs au ruban de son titre, au passage.
    crate::ribbon::harvest(url, &image, cap.and_then(|cap| cap.tile));
    if let Some(tile) = cap.and_then(|cap| cap.tile) {
        image = tile_of(image, tile);
    }
    if let Some(cap) = cap {
        let (w, h) = image.dimensions();
        let (rw, rh) = (cap.width as f32 / w as f32, cap.height as f32 / h as f32);
        let scale = if cap.contain { rw.min(rh) } else { rw.max(rh) };
        // Jamais agrandie… sauf FLOUTÉE (D-39) : le halo part d'une source de 128 px que la référence
        // agrandit huit fois — le flou efface le grain ; restée à 128 px, sa marge transparente (trois
        // rayons, calculés pour la taille demandée) la rétrécissait derrière le cadre.
        if scale < 1.0 || cap.blur > 0 {
            let nw = ((w as f32 * scale).round() as u32).max(1);
            let nh = ((h as f32 * scale).round() as u32).max(1);
            image = image::imageops::resize(&image, nw, nh, FilterType::Triangle);
        }
        if !cap.contain {
            let (w, h) = image.dimensions();
            let aspect = cap.width as f32 / cap.height as f32;
            let cw = ((h as f32 * aspect).round() as u32).clamp(1, w);
            let ch = ((w as f32 / aspect).round() as u32).clamp(1, h);
            if cw < w || ch < h {
                image = image::imageops::crop_imm(&image, (w - cw) / 2, (h - ch) / 2, cw, ch).to_image();
            }
        }
    }
    if let Some(cap) = cap.filter(|cap| cap.blur > 0) {
        image = super::blur::blurred(&image, cap.blur);
    }
    if let Some(cap) = cap.filter(|cap| cap.saturate != 100) {
        super::blur::saturate(&mut image, cap.saturate as f32 / 100.0);
    }
    for pixel in image.as_chunks_mut::<4>().0 {
        pixel.swap(0, 2);
    }
    let frames: SmallVec<[Frame; 1]> = SmallVec::from_buf([Frame::new(image)]);
    Ok(Arc::new(RenderImage::new(frames)))
}

/// La case (`col`, `row`) d'une planche de `columns` × `rows` vignettes ; la planche entière si la
/// case n'y tient pas (une planche plus petite qu'annoncé).
pub(super) fn tile_of(sheet: image::RgbaImage, [columns, rows, col, row]: [u32; 4]) -> image::RgbaImage {
    let (w, h) = sheet.dimensions();
    let (tw, th) = (w / columns.max(1), h / rows.max(1));
    if tw == 0 || th == 0 || col >= columns || row >= rows {
        return sheet;
    }
    image::imageops::crop_imm(&sheet, col * tw, row * th, tw, th).to_image()
}

#[cfg(test)]
#[path = "loader_tests.rs"]
mod tests;
