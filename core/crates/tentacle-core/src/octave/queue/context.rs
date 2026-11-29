//! Le TITRE de la seconde file à l'écran (« Suite de l'album »…), lu sur le
//! contexte de la file — `octave/queueContextLabel.ts`.

/// « album », « playlist », « artist », « liked », « mood », « radio » ou « other ».
pub fn queue_context_kind(context_id: Option<&str>) -> &'static str {
    let Some(context_id) = context_id else {
        return "other";
    };
    if context_id == "liked" || context_id == "playlist:liked" {
        return "liked";
    }
    let prefix = context_id.split(':').next().unwrap_or("");
    let kind = match prefix {
        "album" => "album",
        "playlist" => "playlist",
        "artist" => "artist",
        "mood" => "mood",
        "radio" => "radio",
        _ => return "other",
    };
    // Le préfixe seul, ou suivi de rien (« album: ») : pas un contexte nommé.
    if context_id.len() > prefix.len() + 1 {
        kind
    } else {
        "other"
    }
}

/// La clé i18n (espace `music`) du titre de la file du contexte.
pub fn queue_context_title_key(context_id: Option<&str>) -> &'static str {
    match queue_context_kind(context_id) {
        "album" => "queue.fromAlbum",
        "playlist" => "queue.fromPlaylist",
        "artist" => "queue.fromArtist",
        "liked" => "queue.fromLiked",
        "mood" => "queue.fromMood",
        "radio" => "queue.fromRadio",
        _ => "queue.fromContext",
    }
}
