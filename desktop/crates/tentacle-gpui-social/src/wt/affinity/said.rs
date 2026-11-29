//! Une phrase du moteur (`WtAffinitySaid`) dite dans la langue de l'interface : son nom de type
//! (`affinityKind*`) traduit, et le titre que le texte ne place pas dit après lui
//! (`${t("affinityMatchTitle")} ${title}`).
use tentacle_client::{WtAffinityKind, WtAffinitySaid};
use tentacle_gpui_kit::i18n;

/// Le nom d'un type (« Films », « Séries », « Animés »).
pub fn kind_label(kind: WtAffinityKind) -> String {
    i18n::tr(&format!("watchTogether:{}", kind.label_key()))
}

pub fn text(said: &WtAffinitySaid) -> String {
    let key = format!("watchTogether:{}", said.key);
    let mut params: Vec<(&str, String)> = Vec::new();
    if let Some(name) = &said.name {
        params.push(("name", name.clone()));
    }
    if let Some(title) = &said.title {
        params.push(("title", title.clone()));
    }
    if let Some(kind) = said.kind {
        params.push(("kind", kind_label(kind)));
    }
    let text = i18n::tr_with(&key, &params);
    match &said.title {
        Some(title) if !i18n::tr(&key).contains("{{title}}") => format!("{text} {title}"),
        _ => text,
    }
}
