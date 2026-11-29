//! Les DIAPOSITIVES de la bannière de l'accueil — `resolveBackdrop`,
//! `heroLogoUrl`, `HeroContent` et `CardQuickActions` de l'ancien web : pour
//! chaque titre choisi, son fond et son logo aux tailles de l'ancien web, ce
//! que la bannière en écrit, et sa carte (les marqueurs de Ma liste, du favori
//! et du « vu » — ses trois actions rondes — et le titre qu'elles visent).

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::card_model::{CardModel, CardOptions};
use super::cards::build_cards;
use super::fetch::Remote;
use super::hero_text::{HeroText, hero_text};
use crate::context::CoreContext;
use crate::jellyfin::JellyfinClient;
use crate::jellyfin::models::MediaItem;
use crate::library::cards::image_url::{ImageBox, halo_image_url, image_url_boxed};
use crate::library::detail::images::resolve_logo_image;
use crate::library::home::hero::hero_image_for;

/// Un titre de la bannière, prêt à dessiner.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct HeroSlide {
    pub item: MediaItem,
    /// Le fond (`Backdrop`, à défaut `Thumb` ou l'affiche), 1920 de large ; `null` : aucune image.
    pub image_url: Option<String>,
    /// La source du HALO (`AmbilightLayer`) : la même image, 128 de large, qualité 70 —
    /// dérisoire exprès, le flou n'a plus qu'à finir le lissage ; `null` : pas de halo.
    pub halo_url: Option<String>,
    /// Le logo, 500 de large ; `null` : le titre écrit.
    pub logo_url: Option<String>,
    /// Ce que la bannière écrit sur ce titre.
    pub text: HeroText,
    /// Sa carte : marqueurs (Ma liste, favori, vu) et titre visé par Ma liste et le favori.
    pub card: CardModel,
    /// Une diapositive « Pour vous » (modes `reco*`) : la clé de la recommandation (`movie:603`) —
    /// son habit (`RecoHeroContent`) et « Ne plus me proposer ». Absente : une diapositive de la
    /// bibliothèque.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub reco_key: Option<String>,
}

pub async fn hero_slides(context: &CoreContext, remote: &Remote, items: &[MediaItem]) -> Vec<HeroSlide> {
    let jellyfin = &remote.jellyfin;
    let cards = build_cards(context, remote, items.to_vec(), CardOptions::default()).await;
    items
        .iter()
        .zip(cards)
        .map(|(item, card)| {
            let (image_url, halo_url) = slide_images(jellyfin, item);
            HeroSlide {
                image_url,
                halo_url,
                logo_url: resolve_logo_image(item).map(|logo| {
                    image_url_boxed(
                        jellyfin,
                        &logo.id,
                        "Logo",
                        ImageBox::width(500),
                        Some(90),
                        Some(&logo.tag),
                    )
                }),
                text: hero_text(item),
                item: item.clone(),
                card,
                reco_key: None,
            }
        })
        .collect()
}

/// Le fond d'un titre (1920 de large) et la source de son halo : la MÊME image, réduite.
pub fn slide_images(jellyfin: &JellyfinClient, item: &MediaItem) -> (Option<String>, Option<String>) {
    let Some(image) = hero_image_for(item, &[]) else {
        return (None, None);
    };
    let backdrop = image_url_boxed(
        jellyfin,
        &image.id,
        image.r#type,
        ImageBox::width(1920),
        Some(85),
        Some(&image.tag),
    );
    let halo = halo_image_url(jellyfin, &image.id, image.r#type, Some(&image.tag));
    (Some(backdrop), Some(halo))
}
