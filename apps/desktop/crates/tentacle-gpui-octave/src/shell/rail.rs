//! Ce qu'Octave met dans la COLONNE de l'app (`kit::column`) : ses vues, puis les playlists du compte. Une
//! playlist y accueille un titre glissé et a son menu au clic droit ; « Importer » vit au bout de l'intertitre.
//! Hors ligne, seulement ce que la musique gardée sert (`octave.modeScope`).
use gpui::{App, Global, prelude::*};
use tentacle_gpui_kit::column::{self, ColumnEntry, ColumnSection};
use tentacle_gpui_kit::icons::Icon;
use tentacle_gpui_kit::{engine, i18n, t, theme};

use crate::components::collection_menu;
use crate::components::collection_subject::Subject;
use crate::components::track_drag::DraggedTrack;
use crate::data::models::Playlist;
use crate::data::{offline, playlist_pick, scope};
use crate::paths;

/// Nom (`modeScope`), adresse, libellé, icône au trait, icône pleine.
const DESTINATIONS: [(&str, &str, &str, Icon, Icon); 5] = [
    ("home", paths::HOME, "music:nav.home", Icon::House, Icon::HouseFill),
    (
        "search",
        paths::SEARCH,
        "music:nav.search",
        Icon::MagnifyingGlass,
        Icon::MagnifyingGlassFill,
    ),
    (
        "library",
        paths::LIBRARY,
        "music:nav.library",
        Icon::Books,
        Icon::BooksFill,
    ),
    ("liked", paths::LIKED, "music:nav.liked", Icon::Heart, Icon::HeartFill),
    (
        "playlists",
        paths::PLAYLISTS,
        "music:nav.playlists",
        Icon::Playlist,
        Icon::PlaylistFill,
    ),
];

/// La liste posée, en une ligne : rien ne se repose tant qu'elle ne change pas.
#[derive(Default)]
struct Told(String);

impl Global for Told {}

/// À chaque rendu de la coquille d'Octave (et au lancement, sans playlist) : ne coûte rien deux fois.
pub fn publish(playlists: &[Playlist], cx: &mut App) {
    let offered = scope::current(cx);
    // Au lancement, le moteur n'est pas encore là : ses vues d'office suffisent, le reste vient au premier rendu.
    let alive = engine::is_installed(cx);
    let kept = alive && offline::kept(cx).is_some_and(|kept| kept.visible);
    let imports = alive && offered.writes && crate::views::import_playlist::available(cx);
    let mut told = format!(
        "{}|{}|{kept}|{imports}",
        i18n::current_lang().code(),
        offered.destinations.join(",")
    );
    for playlist in playlists {
        told.push_str(&format!(
            "|{}:{}:{}",
            playlist.jellyfin_id, playlist.name, playlist.editable
        ));
    }
    if cx.default_global::<Told>().0 == told {
        return;
    }
    cx.default_global::<Told>().0 = told;
    let mut entries: Vec<ColumnEntry> = DESTINATIONS
        .into_iter()
        .filter(|(name, ..)| scope::offers(name, cx))
        .map(|(name, to, label, icon, filled)| {
            ColumnEntry::new(format!("octave-nav-{name}"), t!(label), icon, to).filled(filled)
        })
        .collect();
    if kept {
        let label = t!("mueOctave:downloaded");
        entries.push(ColumnEntry::new(
            "octave-nav-device",
            label,
            Icon::DownloadSimple,
            paths::DEVICE,
        ));
    }
    let label = t!("octaveShell:settings.nav");
    entries.push(ColumnEntry::new(
        "octave-nav-settings",
        label,
        Icon::SlidersHorizontal,
        paths::SETTINGS,
    ));
    let mut sections = vec![ColumnSection::new(entries)];
    if !playlists.is_empty() || imports {
        let lines = playlists.iter().map(entry).collect();
        let mut section = ColumnSection::titled(t!("music:nav.playlists"), lines);
        if imports {
            section = section.action(
                "octave-rail-import",
                t!("musicImport:entry"),
                Icon::ArrowSquareIn,
                |_, cx| crate::views::import_playlist::open(cx),
            );
        }
        sections.push(section);
    }
    // Après ce rendu : la colonne se redessine.
    cx.defer(move |cx| column::set_sections(cx, paths::HOME, sections));
}

fn entry(playlist: &Playlist) -> ColumnEntry {
    let subject = Subject::Playlist(playlist.clone());
    let line = ColumnEntry::new(
        format!("octave-rail-pl-{}", playlist.jellyfin_id),
        playlist.name.clone(),
        Icon::Playlist,
        paths::playlist(&playlist.jellyfin_id),
    )
    .filled(Icon::PlaylistFill)
    .on_menu(move |at, _, cx| collection_menu::open_at(subject.clone(), at, cx));
    if !playlist.editable {
        return line;
    }
    let playlist = playlist.clone();
    line.dress(move |line| {
        let playlist = playlist.clone();
        line.drag_over::<DraggedTrack>(|style, _, _, _| {
            let p = theme::palette();
            style.bg(p.accent_soft).text_color(p.text_primary)
        })
        .on_drop(move |dragged: &DraggedTrack, _, cx| playlist_pick::add_to(&dragged.track, &playlist, false, cx))
    })
}
