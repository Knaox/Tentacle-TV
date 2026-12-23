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
use smol::lock::Semaphore;

use super::diagnose;
use super::encoded::EncodedCache;
use super::slots::Slots;

/// Les décodages menés en même temps (voir `ImageLoader::load`) : 2, ou `TENTACLE_IMAGE_DECODES`
/// (banc de mesure).
static DECODES: std::sync::LazyLock<Semaphore> = std::sync::LazyLock::new(|| {
    let limit = std::env::var("TENTACLE_IMAGE_DECODES")
        .ok()
        .and_then(|value| value.parse().ok());
    Semaphore::new(limit.unwrap_or(2).max(1))
});

/// Marqueur de la taille de décodage, en fragment d'adresse (jamais envoyé).
pub const DECODE_FRAGMENT: &str = "#gpui-decode=";

/// Connexions simultanées vers le serveur (Chromium : 6 par hôte).
const MAX_CONNECTIONS: usize = 6;
/// Dont, au plus, pour des images seulement À L'APPROCHE de l'écran TANT QU'une image à l'écran
/// charge (D-32, `slots.rs`) : la page qui arrive n'attend que celles qu'on VOIT. Une file unique,
/// premier venu premier servi, les faisait attendre derrière les affiches de bas de page et du
/// bout des rangées (72 à 86 à l'accueil) ; plus rien à l'écran, l'approche a toutes les places.
const NEAR_CONNECTIONS: usize = 2;
/// Les décodages d'images à l'approche (un sur les deux places de `DECODES`).
static NEAR_DECODES: Semaphore = Semaphore::new(1);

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
            .user_agent(USER_AGENT)
            .build()
            .ok();
        Self {
            client,
            slots: Slots::new(MAX_CONNECTIONS, NEAR_CONNECTIONS),
            encoded: Mutex::new(EncodedCache::new(encoded_budget)),
        }
    }

    /// Octets encodés de l'image (cache, sinon réseau) puis décodage. `near` : l'image n'est
    /// qu'à l'APPROCHE de l'écran — elle passe après celles qu'on voit (`NEAR_CONNECTIONS`).
    pub async fn load(self: Arc<Self>, uri: String, near: bool) -> Result<Arc<RenderImage>> {
        // Déjà décodée à cette taille : relue du disque, ni réseau ni décodage (`spill.rs`, I-7).
        let (url, cap) = split_decode_cap(&uri);
        // Une image ENTIÈRE dit la peau de son film au passage (`theme::extract`) ; un flou, une
        // case de planche, non.
        let whole = cap.is_none_or(|cap| cap.blur == 0 && cap.saturate == 0 && cap.tile.is_none());
        if let Some(image) = super::spill::read(&uri).await {
            if whole {
                crate::theme::extract::learn(url, &image);
            }
            return Ok(image);
        }
        let mut span = super::trace::Span::start(url);
        let bytes = self.bytes_for(url.to_string(), near).await?;
        super::trace::fetched(&mut span, bytes.len());
        let kept = bytes.clone();
        // Un décodage tient l'image ENTIÈRE (une affiche de fond 4K : ~33 Mo, plus ses copies de
        // conversion, de réduction et de flou) : sans borne, l'accueil en lançait des dizaines à la
        // fois — pics de +2 Go de mémoire privée mesurés sous Windows (18/11). Deux à la fois.
        let _near = if near { Some(NEAR_DECODES.acquire().await) } else { None };
        let _decoding = DECODES.acquire().await;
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
            diagnose::undecoded(url, &kept, err)
        })
    }

    /// Les octets ENCODÉS d'une adresse (sans marqueur) : le cache, sinon le réseau.
    pub(super) async fn bytes(&self, url: String) -> Result<Arc<[u8]>> {
        self.bytes_for(url, false).await
    }

    pub(super) async fn bytes_for(&self, url: String, near: bool) -> Result<Arc<[u8]>> {
        if let Some(path) = super::local::path(&url) {
            let bytes = smol::unblock(move || std::fs::read(path))
                .await
                .context("fichier local")?;
            return Ok(bytes.into());
        }
        let cached = self.encoded.lock().unwrap().get(&url);
        if let Some(bytes) = cached {
            return Ok(bytes);
        }
        let _slot = self.slots.acquire(near).await;
        let bytes: Arc<[u8]> = self.fetch(url.clone()).await?.into();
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
            let response = response.error_for_status()?;
            let content_type = response
                .headers()
                .get(reqwest::header::CONTENT_TYPE)
                .and_then(|value| value.to_str().ok())
                .map(str::to_owned);
            Ok::<_, reqwest::Error>((response.bytes().await?.to_vec(), content_type))
        });
        match task.await {
            Ok(Ok((bytes, _))) if diagnose::decodable(&bytes) => Ok(bytes),
            // Une page d'erreur, un SVG, un corps vide… : refusé ICI, jamais gardé comme une image.
            Ok(Ok((bytes, content_type))) => Err(diagnose::unsupported(&label, content_type.as_deref(), &bytes)),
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

/// Ce que le marqueur de décodage demande.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DecodeCap {
    pub width: u32,
    pub height: u32,
    /// `object-fit: contain` : l'image entière tient dans la boîte ; sinon
    /// `cover` : elle la couvre, recadrée au centre à ses proportions.
    pub contain: bool,
    /// Un FLOU gaussien (écart type, en pixels décodés) : l'image est posée sur un fond
    /// transparent élargi de trois rayons de chaque côté, puis floutée — alpha compris : ses bords
    /// deviennent une lueur (`filter: blur()` de la référence, que GPUI n'a pas).
    pub blur: u32,
    /// Une SATURATION en pour cent (`saturate()` × 100 ; 0 : aucune), après le flou.
    pub saturate: u32,
    /// Une seule CASE d'une planche (colonnes, rangées, colonne, rangée), découpée AVANT tout le
    /// reste : seule elle est gardée (`ImageBox::tile`, I-7).
    pub tile: Option<[u32; 4]>,
}

/// L'adresse sans son marqueur, et la taille de décodage qu'il porte
/// (`#gpui-decode=LxH` ou `#gpui-decode=LxH,contain`).
pub fn split_decode_cap(uri: &str) -> (&str, Option<DecodeCap>) {
    let Some(at) = uri.find(DECODE_FRAGMENT) else {
        return (uri, None);
    };
    let mut parts = uri[at + DECODE_FRAGMENT.len()..].split(',');
    let dims = parts.next().unwrap_or("");
    let (mut contain, mut blur, mut saturate, mut tile) = (false, 0, 0, None);
    for part in parts {
        if let Some(cell) = part.strip_prefix("tile=") {
            let numbers: Vec<u32> = cell.split(':').filter_map(|n| n.parse().ok()).collect();
            tile = <[u32; 4]>::try_from(numbers).ok();
        } else if let Some(radius) = part.strip_prefix("blur=") {
            blur = radius.parse().unwrap_or(0);
        } else if let Some(amount) = part.strip_prefix("sat=") {
            saturate = amount.parse().unwrap_or(0);
        } else {
            contain |= part == "contain";
        }
    }
    let cap = dims.split_once('x').and_then(|(w, h)| {
        let (width, height) = (w.parse().ok()?, h.parse().ok()?);
        (width > 0 && height > 0).then_some(DecodeCap {
            width,
            height,
            contain,
            blur,
            saturate,
            tile,
        })
    });
    (&uri[..at], cap)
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
    if let Some(cap) = cap.filter(|cap| cap.saturate > 0 && cap.saturate != 100) {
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
