//! « Pour vous » et les mix de l'accueil d'Octave (`MusicHomeForYou`, `MusicHomeMix`) — lus du moteur,
//! repris de l'écran Dioxus (`home/for_you.rs`, `home/mix.rs`).

use serde_json::Value;

use super::models::{Album, Artist, Track};

/// « Pour vous » (`MusicHomeForYou`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ForYou {
    pub recent_albums: Vec<Album>,
    pub recent_artists: Vec<Artist>,
    pub mixes: Vec<Mix>,
    /// « Parce que vous avez écouté X » : le nom de X, sa clé, et d'autres albums de lui.
    pub because: Vec<(String, String, Vec<Album>)>,
}

impl ForYou {
    pub fn read(value: Option<&Value>) -> Self {
        let Some(value) = value else {
            return Self::default();
        };
        let because = value
            .get("because")
            .and_then(Value::as_array)
            .map(|rows| {
                rows.iter()
                    .filter_map(|row| {
                        let artist = row.get("artist")?;
                        Some((
                            artist.get("name")?.as_str()?.to_owned(),
                            artist.get("key").and_then(Value::as_str).unwrap_or_default().to_owned(),
                            Album::list(row.get("albums")),
                        ))
                    })
                    .collect()
            })
            .unwrap_or_default();
        Self {
            recent_albums: Album::list(value.get("recentAlbums")),
            recent_artists: Artist::list(value.get("recentArtists")),
            mixes: Mix::list(value.get("mixes")),
            because,
        }
    }
}

/// Un mix de l'accueil (`MusicHomeMix`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mix {
    /// Stable pour la journée : `artist:<id>` ou `favorites`.
    pub id: String,
    /// Le nom de l'artiste qui donne son nom au mix, s'il y en a un.
    pub artist: Option<String>,
    /// Les artistes du mix, les plus présents d'abord.
    pub artist_names: Vec<String>,
    pub tracks: Vec<Track>,
}

impl Mix {
    pub fn list(values: Option<&Value>) -> Vec<Self> {
        let read = |mix: &Value| {
            let by_artist = mix.get("kind").and_then(Value::as_str) == Some("artist");
            Some(Self {
                id: mix.get("id")?.as_str()?.to_owned(),
                artist: mix
                    .pointer("/artist/name")
                    .and_then(Value::as_str)
                    .filter(|_| by_artist)
                    .map(str::to_owned),
                artist_names: mix
                    .get("artistNames")
                    .and_then(|names| serde_json::from_value(names.clone()).ok())
                    .unwrap_or_default(),
                tracks: Track::list(mix.get("tracks")),
            })
        };
        values
            .and_then(Value::as_array)
            .map(|mixes| mixes.iter().filter_map(read).collect())
            .unwrap_or_default()
    }
}

impl Mix {
    /// La file d'un mix : sa propre clé de contexte (le mix en cours se reconnaît sur sa carte).
    pub fn context(&self) -> String {
        format!("home:mix:{}", self.id)
    }

    /// « Mix Artiste », sinon « Vos coups de cœur » (`mixTitle`).
    pub fn title(&self) -> String {
        match &self.artist {
            Some(artist) => tentacle_gpui_kit::t!("music:octaveHome.mixArtist", artist = artist.clone()),
            None => tentacle_gpui_kit::t!("music:octaveHome.mixFavorites"),
        }
    }

    /// Le sous-titre : les artistes du mix (trois au plus), en liste ordinaire (`Intl.ListFormat`).
    pub fn subtitle(&self) -> String {
        let names: Vec<String> = self.artist_names.iter().take(3).cloned().collect();
        let french = tentacle_gpui_kit::i18n::current_lang() == tentacle_gpui_kit::i18n::Lang::Fr;
        let and = if french { "et" } else { "and" };
        match names.as_slice() {
            [] => String::new(),
            [one] => one.clone(),
            [one, two] => format!("{one} {and} {two}"),
            [head @ .., last] => format!("{}{} {and} {last}", head.join(", "), if french { "" } else { "," }),
        }
    }

    /// Les `count` premières pochettes DISTINCTES du mix.
    pub fn covers(&self, count: usize) -> Vec<String> {
        let mut urls: Vec<String> = Vec::new();
        for url in self.tracks.iter().filter_map(|track| track.artwork_url.clone()) {
            if urls.len() == count {
                break;
            }
            if !urls.contains(&url) {
                urls.push(url);
            }
        }
        urls
    }

    /// Quatre pochettes DISTINCTES pour une mosaïque ; moins de quatre : la première seule (`mixMosaic`).
    pub fn mosaic(&self) -> Vec<String> {
        let mut urls = self.covers(4);
        if urls.len() == 4 {
            return urls;
        }
        urls.truncate(1);
        urls
    }
}
