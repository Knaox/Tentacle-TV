//! UNE CARTE LÉGÈRE. Jellyfin rend chaque titre avec toutes ses sources et toutes leurs pistes : un film en compte vite
//! trente (les sous-titres de chaque langue), un demi-kilo-octet pièce. Une grille rangée par couleur tient la
//! bibliothèque ENTIÈRE, et chaque rangée ses cartes en quatre copies : des dizaines de Mo de pistes que personne ne lit.
//!
//! D'une carte, seules les puces du survol relisent les pistes (`kit/cards/meta_chips.rs` → `cardMeta` du moteur) : la
//! qualité (l'image, le son) et les langues (le son ; « VOSTFR » se lit aux sous-titres français) de la PREMIÈRE
//! source. Le reste part à l'arrivée : les autres pistes, et ce qui a déjà donné ce qu'on en montre (les étiquettes
//! d'images, devenues des adresses). La fiche, le lecteur et le hors ligne lisent leur titre eux-mêmes.
use tentacle_client::CardModel;

fn french(language: Option<&str>) -> bool {
    language.is_some_and(|language| language.to_lowercase().starts_with("fr"))
}

/// La carte sans les pistes que ses puces ne lisent pas. PUR.
pub fn light(mut card: CardModel) -> CardModel {
    let item = &mut card.item;
    if let Some(sources) = &mut item.media_sources {
        sources.truncate(1);
        sources.shrink_to_fit();
        // Avec une source, le moteur ne regarde plus les pistes du titre lui-même.
        if !sources.is_empty() {
            item.media_streams = None;
        }
    }
    let of_the_source = (item.media_sources.iter_mut().flatten()).filter_map(|source| source.media_streams.as_mut());
    for streams in of_the_source.chain(item.media_streams.as_mut()) {
        streams.retain(|stream| match stream.r#type.as_deref() {
            Some("Subtitle") => french(stream.language.as_deref()),
            Some("Video" | "Audio") => true,
            _ => false,
        });
        streams.shrink_to_fit();
    }
    // Les planches de vignettes : la case d'une reprise est déjà calculée (`resume_frame`). Les images : leurs adresses
    // aussi (`poster_url`, `banner_url`, `logo_url`). Personne ne lit le reste d'une carte.
    item.trickplay = None;
    item.image_tags = None;
    item.studios = None;
    item.people = None;
    item.chapters = None;
    item.external_urls = None;
    item.remote_trailers = None;
    card
}

pub fn light_all(cards: Vec<CardModel>) -> Vec<CardModel> {
    cards.into_iter().map(light).collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn card(item: serde_json::Value) -> CardModel {
        let model = json!({
            "key": "f", "item": item, "markers": { "statuses": [] }, "markersEmpty": true, "markerLabelParts": [],
            "listTargetId": "f", "banner": null, "poster": null, "logo": null, "bannerUrl": null, "posterUrl": null,
            "logoUrl": null, "bannerHaloUrl": null, "watchStatus": "unwatched", "progressPercent": 0.0,
            "qualityBadges": null, "latestCaption": null, "episodeCode": null, "detailQuery": "",
        });
        serde_json::from_value(model).expect("une carte")
    }

    /// `(type, langue)` de chaque piste gardée de la première source.
    fn kept(card: &CardModel) -> Vec<(String, String)> {
        let source = card.item.media_sources.as_ref().and_then(|sources| sources.first());
        let streams = source
            .and_then(|source| source.media_streams.clone())
            .unwrap_or_default();
        let said = |text: Option<String>| text.unwrap_or_default();
        streams
            .into_iter()
            .map(|one| (said(one.r#type), said(one.language)))
            .collect()
    }

    #[test]
    fn a_film_of_many_tracks_keeps_what_its_chips_say() {
        let languages = ["eng", "fre", "ger", "spa", "ita", "jpn", "por", "FR-ca"];
        let subtitles = languages.map(|language| json!({ "Type": "Subtitle", "Language": language }));
        let mut streams = vec![
            json!({ "Type": "Video", "Width": 3840, "Height": 2160 }),
            json!({ "Type": "Audio", "Language": "eng", "IsDefault": true }),
            json!({ "Type": "Audio", "Language": "jpn" }),
            json!({ "Type": "EmbeddedImage" }),
        ];
        streams.extend(subtitles);
        let light = light(card(json!({
            "Id": "f", "Name": "F", "Type": "Movie", "Overview": "Un film.",
            "ProviderIds": { "Tmdb": "603" }, "ImageTags": { "Primary": "a" }, "Studios": [{ "Name": "S", "Id": "s" }],
            "MediaSources": [{ "Id": "a", "MediaStreams": streams }, { "Id": "b", "MediaStreams": streams }],
            "MediaStreams": streams,
        })));
        let expected = [
            ("Video", ""),
            ("Audio", "eng"),
            ("Audio", "jpn"),
            ("Subtitle", "fre"),
            ("Subtitle", "FR-ca"),
        ];
        assert_eq!(
            kept(&light),
            expected.map(|(kind, language)| (kind.to_owned(), language.to_owned()))
        );
        assert_eq!(
            light.item.media_sources.as_ref().map(Vec::len),
            Some(1),
            "la première source, seule"
        );
        assert!(light.item.media_streams.is_none());
        assert_eq!(
            light.item.overview.as_deref(),
            Some("Un film."),
            "le reste du titre ne bouge pas"
        );
        // Sa bande-annonce se cherche par là.
        assert!(light.item.provider_ids.is_some());
        assert!(light.item.image_tags.is_none() && light.item.studios.is_none());
    }

    #[test]
    fn a_title_without_sources_keeps_its_own_tracks() {
        let tracks = json!([{ "Type": "Audio", "Language": "eng" }, { "Type": "Subtitle", "Language": "ger" }]);
        let own = light(card(
            json!({ "Id": "f", "Name": "F", "Type": "Movie", "MediaStreams": tracks }),
        ));
        assert_eq!(own.item.media_streams.map(|streams| streams.len()), Some(1));
        // Une série n'en a pas : rien ne s'invente.
        let series = light(card(json!({ "Id": "s", "Name": "S", "Type": "Series" })));
        assert!(series.item.media_sources.is_none() && series.item.media_streams.is_none());
    }
}
