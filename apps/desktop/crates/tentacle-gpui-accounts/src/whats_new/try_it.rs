//! « Essayer » : l'écran où la nouveauté se voit. `/library` n'est pas une adresse : c'est la première
//! bibliothèque de films du compte, trouvée au clic, rangée par couleur.
use gpui::App;
use tentacle_client::{LibraryAnswer, LibraryEntry, LibraryIntent, RemoteDataAnswer, RemoteDataIntent};
use tentacle_gpui_kit::{engine, route};

const LIBRARY: &str = "/library";

/// Celle qui se range le mieux par couleur : des films ; à défaut, la première qui n'est pas de la musique. PUR.
fn pick(libraries: &[LibraryEntry]) -> Option<&str> {
    let kind = |entry: &LibraryEntry| entry.view.collection_type.clone().unwrap_or_default();
    let shown = |entry: &&LibraryEntry| !matches!(kind(entry).as_str(), "music" | "playlists");
    let films = libraries.iter().find(|entry| kind(entry) == "movies");
    films
        .or_else(|| libraries.iter().find(shown))
        .map(|entry| entry.view.id.as_str())
}

pub(super) fn go(path: &str, cx: &mut App) {
    if path != LIBRARY {
        route::navigate(path, cx);
        return;
    }
    let client = engine::client(cx);
    cx.spawn(async move |cx| {
        let asked = LibraryIntent::RemoteData(RemoteDataIntent::Libraries {});
        let found = match client.ask(asked).await {
            Ok(LibraryAnswer::RemoteData(RemoteDataAnswer::Libraries(entries))) => pick(&entries).map(str::to_owned),
            _ => None,
        };
        // Sans bibliothèque, l'accueil : un bouton mène toujours quelque part.
        let path = found.map_or_else(|| "/".to_owned(), |id| format!("{LIBRARY}/{id}?sort=Color"));
        cx.update(|cx| route::navigate(path.as_str(), cx));
    })
    .detach();
}
