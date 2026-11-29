//! Le CATALOGUE d'un titre en connexion DIRECTE : ce que Jellyfin sait
//! (`trailer_library`), mis dans la forme et l'ORDRE du catalogue du serveur —
//! mêmes règles (`trailer_list`, `trailer_rank`), deux sources seulement : les
//! bandes-annonces LOCALES et les `RemoteTrailers` (YouTube). Portage de
//! `catalog/catalogEntries.ts` (`localEntries`, `jellyfinRemoteEntries`) et de
//! la fin de `catalogBuild.ts`. Règle pure.
//!
//! La langue qui décide des versions est celle de l'INTERFACE : le jeton d'un
//! compte ne lit pas la langue des métadonnées de Jellyfin.

use super::features::TRAILER_RELAY;
use super::trailer_catalog::{TrailerCatalog, TrailerEntry, TrailerPlayback, TrailerScope};
use super::trailer_library::{LibraryTitle, LocalTrailer, RemoteTrailer, TitleLookup, library_title};
use super::trailer_list::{TrailerKind, parse_youtube_id, trailer_kind};
use super::trailer_rank::{
    CatalogTarget, MAX_ENTRIES, catalog_scopes, played_trailer_version, rank_catalog_entries, trailer_version_of,
};
use super::youtube::held_audio_lang;
use crate::context::CoreContext;
use crate::library::remote::fetch::Remote;

/// Les bandes-annonces locales : toujours en tête de leur portée.
fn local_entries(trailers: &[LocalTrailer], lang: Option<&str>) -> Vec<TrailerEntry> {
    trailers
        .iter()
        .map(|trailer| {
            let name = Some(trailer.name.as_str());
            let teaser = trailer_kind(name, None, &[]) == TrailerKind::Teaser;
            TrailerEntry {
                scope: trailer.scope.clone(),
                playback: TrailerPlayback::Jellyfin {
                    item_id: trailer.item_id.clone(),
                },
                name: trailer.name.clone(),
                version: trailer_version_of(name, None, lang).to_owned(),
                r#type: if teaser { "teaser" } else { "trailer" }.to_owned(),
                source: "local".to_owned(),
            }
        })
        .collect()
}

/// Les `RemoteTrailers` de Jellyfin (sans type ni langue), du film ou de la
/// série : ce qui n'est ni une bande-annonce ni un teaser n'entre pas.
fn remote_entries(
    trailers: &[RemoteTrailer],
    scope: &TrailerScope,
    lang: Option<&str>,
    title_names: &[String],
) -> Vec<TrailerEntry> {
    trailers
        .iter()
        .filter_map(|trailer| {
            let yt_id = parse_youtube_id(Some(&trailer.url))?;
            let name = trailer.name.as_deref();
            let kind = match trailer_kind(name, None, title_names) {
                TrailerKind::Trailer => "trailer",
                TrailerKind::Teaser => "teaser",
                TrailerKind::Other => return None,
            };
            Some(TrailerEntry {
                scope: scope.clone(),
                playback: TrailerPlayback::Youtube { yt_id },
                name: name.unwrap_or("").to_owned(),
                version: trailer_version_of(name, None, lang).to_owned(),
                r#type: kind.to_owned(),
                source: "jellyfin".to_owned(),
            })
        })
        .collect()
}

/// `(lang ?? "").slice(0, 2).toLowerCase() || null`.
fn primary(lang: Option<&str>) -> Option<String> {
    let code: String = lang?.chars().take(2).collect::<String>().to_lowercase();
    (!code.is_empty()).then_some(code)
}

/// Une vidéo YouTube déjà résolue dit ce qu'on y ENTEND : sa version annoncée est corrigée
/// (`heardEntry`) — un doublage par IA n'est jamais une VF, ni dans l'étiquette ni dans le rang.
/// `heard` : la langue de la piste jouée d'une vidéo (`None` : pas résolue, ou une seule piste).
pub fn heard_entries(entries: &mut [TrailerEntry], lang: Option<&str>, heard: impl Fn(&str) -> Option<String>) {
    for entry in entries {
        if let TrailerPlayback::Youtube { yt_id } = &entry.playback {
            let audio = heard(yt_id);
            entry.version = played_trailer_version(&entry.version, audio.as_deref(), lang);
        }
    }
}

/// Le catalogue du titre : les locales et — `online` — les distantes, rangées, huit au plus.
/// `online` faux : le cœur ne sait pas LIRE une vidéo en ligne ici, elles ne sont pas proposées.
pub fn library_catalog(title: &LibraryTitle, lang: Option<&str>, online: bool) -> TrailerCatalog {
    library_catalog_heard(title, lang, online, |_| None)
}

/// Le même, les versions corrigées par ce qu'on entend des vidéos déjà résolues.
pub fn library_catalog_heard(
    title: &LibraryTitle,
    lang: Option<&str>,
    online: bool,
    heard: impl Fn(&str) -> Option<String>,
) -> TrailerCatalog {
    let owner_scope = if title.movie {
        TrailerScope::Movie
    } else {
        TrailerScope::Series
    };
    let mut entries = local_entries(&title.local, lang);
    if online {
        entries.extend(remote_entries(&title.remote, &owner_scope, lang, &title.names));
        heard_entries(&mut entries, lang, heard);
    }
    let target = match (title.movie, title.season) {
        (true, _) => CatalogTarget::Movie,
        (false, Some(season)) => CatalogTarget::Season {
            season,
            seasons: title.seasons.clone(),
        },
        (false, None) => CatalogTarget::Series {
            seasons: title.seasons.clone(),
        },
    };
    TrailerCatalog {
        entries: rank_catalog_entries(&entries, &catalog_scopes(&target), MAX_ENTRIES),
        complete: true,
        language: primary(lang),
    }
}

/// Le catalogue d'un titre de la bibliothèque, servi par JELLYFIN (connexion directe). Un titre
/// absent ou sans bande-annonce possible : vide, complet ; Jellyfin muet : vide, à redemander.
pub async fn catalog_from_library(context: &CoreContext, item_id: &str, lang: Option<&str>) -> Option<TrailerCatalog> {
    let remote = Remote::open(context).ok()?;
    // Une vidéo en ligne n'est proposée que si le cœur sait la lire ici (`discovery.trailerRelay`).
    let online = context.capabilities.provider_of(&TRAILER_RELAY, context).is_some();
    let empty = |complete| TrailerCatalog {
        entries: Vec::new(),
        complete,
        language: primary(lang),
    };
    Some(match library_title(context, &remote, item_id).await {
        TitleLookup::Title(title) => {
            library_catalog_heard(&title, lang, online, |yt_id| held_audio_lang(context, yt_id, lang))
        }
        TitleLookup::None => empty(true),
        TitleLookup::Error => empty(false),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn title(movie: bool, season: Option<f64>) -> LibraryTitle {
        LibraryTitle {
            owner_id: "0c19a6f54d50d8bbbba00f8f4325de45".to_owned(),
            movie,
            season,
            seasons: vec![1.0, 2.0, 3.0],
            remote: Vec::new(),
            local: Vec::new(),
            names: vec!["Le Film".to_owned()],
        }
    }

    fn remote(url: &str, name: &str) -> RemoteTrailer {
        RemoteTrailer {
            url: url.to_owned(),
            name: Some(name.to_owned()),
        }
    }

    fn local(scope: TrailerScope, id: char, name: &str) -> LocalTrailer {
        LocalTrailer {
            scope,
            item_id: id.to_string().repeat(32),
            name: name.to_owned(),
        }
    }

    fn keys(catalog: &TrailerCatalog) -> Vec<String> {
        catalog
            .entries
            .iter()
            .map(|entry| super::super::trailer_rank::playback_key(&entry.playback))
            .collect()
    }

    #[test]
    fn the_local_trailer_comes_first_then_the_french_one() {
        let mut film = title(true, None);
        film.local = vec![
            local(TrailerScope::Movie, 'a', "Teaser"),
            local(TrailerScope::Movie, 'b', "Le Film-trailer"),
        ];
        film.remote = vec![
            remote(
                "https://www.youtube.com/watch?v=AAAAAAAAAAA",
                "Le Film - Bande Annonce [VOST]",
            ),
            remote(
                "https://www.youtube.com/watch?v=BBBBBBBBBBB",
                "Le Film - Bande Annonce [VF]",
            ),
            remote("https://www.youtube.com/watch?v=CCCCCCCCCCC", "Le Film - Making of"),
            remote("https://vimeo.com/1234", "Le Film - Trailer"),
        ];
        let catalog = library_catalog(&film, Some("fr-FR"), true);
        assert_eq!(
            keys(&catalog),
            [
                format!("jf:{}", "b".repeat(32)),
                format!("jf:{}", "a".repeat(32)),
                "yt:BBBBBBBBBBB".to_owned(),
                "yt:AAAAAAAAAAA".to_owned(),
            ]
        );
        assert_eq!(catalog.language.as_deref(), Some("fr"));
        let versions: Vec<&str> = catalog.entries.iter().map(|entry| entry.version.as_str()).collect();
        assert_eq!(versions, ["unknown", "unknown", "localized", "subtitled"]);
        assert!(catalog.entries.iter().skip(2).all(|entry| entry.source == "jellyfin"));
        assert_eq!(catalog.entries[1].r#type, "teaser");
    }

    #[test]
    fn an_episode_sees_its_season_then_the_series() {
        let mut series = title(false, Some(2.0));
        series.local = vec![
            local(TrailerScope::Series, 'a', "Série"),
            local(TrailerScope::Season { season: 3 }, 'b', "Saison 3"),
            local(TrailerScope::Season { season: 2 }, 'c', "Saison 2"),
            local(TrailerScope::Season { season: 1 }, 'd', "Saison 1"),
        ];
        let order: Vec<char> = keys(&library_catalog(&series, None, true))
            .iter()
            .filter_map(|key| key.chars().nth(3))
            .collect();
        // Sa saison, celle d'avant, la série — la saison suivante en dernier (elle divulgâche).
        assert_eq!(order, ['c', 'd', 'a', 'b']);
    }

    #[test]
    fn nothing_known_gives_an_empty_complete_catalog() {
        let catalog = library_catalog(&title(true, None), None, true);
        assert!(catalog.entries.is_empty() && catalog.complete);
        assert_eq!(catalog.language, None);
    }

    #[test]
    fn a_french_label_heard_in_english_is_no_longer_a_french_version() {
        let mut film = title(true, None);
        film.remote = vec![
            remote("https://youtu.be/AAAAAAAAAAA", "Le Film - Bande Annonce [VF]"),
            remote("https://youtu.be/BBBBBBBBBBB", "Le Film - Bande Annonce [VOST]"),
        ];
        // La « VF » résolue joue l'originale anglaise : elle devient une VO, et passe DERRIÈRE la VOST.
        let heard = |yt_id: &str| (yt_id == "AAAAAAAAAAA").then(|| "en-US".to_owned());
        let catalog = library_catalog_heard(&film, Some("fr"), true, heard);
        assert_eq!(keys(&catalog), ["yt:BBBBBBBBBBB", "yt:AAAAAAAAAAA"]);
        assert_eq!(catalog.entries[1].version, "original");
        // Une piste française entendue : une VF, quoi que dise le libellé.
        let french = |_: &str| Some("fr-FR".to_owned());
        let catalog = library_catalog_heard(&film, Some("fr"), true, french);
        assert!(catalog.entries.iter().all(|entry| entry.version == "localized"));
    }

    #[test]
    fn online_videos_are_left_out_where_nothing_can_play_them() {
        let mut film = title(true, None);
        film.local = vec![local(TrailerScope::Movie, 'a', "Le Film-trailer")];
        film.remote = vec![remote("https://youtu.be/AAAAAAAAAAA", "Le Film - Trailer")];
        assert_eq!(
            keys(&library_catalog(&film, None, false)),
            [format!("jf:{}", "a".repeat(32))]
        );
        assert_eq!(library_catalog(&film, None, true).entries.len(), 2);
    }
}
