//! L'ORDRE DE L'ÉCRAN : saisie vide, la palette s'ouvre sur ce qu'on regardait — les reprises, puis les
//! recherches récentes, puis les genres. Une saisie garde l'ordre du moteur. Les options et leurs lignes
//! bougent ensemble : le clavier parcourt ce que l'œil voit.
use tentacle_client::{OmniboxPalette, OmniboxSection};

fn place(section: OmniboxSection) -> u8 {
    match section {
        OmniboxSection::Resume => 0,
        OmniboxSection::Recent => 1,
        _ => 2,
    }
}

/// La réponse dans l'ordre de l'écran. PUR.
pub(super) fn arranged(mut view: OmniboxPalette) -> OmniboxPalette {
    if !view.query.trim().is_empty() {
        return view;
    }
    let mut rows: Vec<_> = view.options.into_iter().zip(view.lines).collect();
    rows.sort_by_key(|(option, _)| place(option.section));
    (view.options, view.lines) = rows.into_iter().unzip();
    view
}

/// La première ligne se montre-t-elle en grand ? Le meilleur résultat, ou la dernière reprise.
pub(super) fn has_hero(view: &OmniboxPalette) -> bool {
    let first = view.options.first().map(|option| option.section);
    matches!(first, Some(OmniboxSection::Top | OmniboxSection::Resume))
}

/// Une section en puces.
pub(super) fn in_chips(section: OmniboxSection) -> bool {
    matches!(
        section,
        OmniboxSection::Facets | OmniboxSection::Genres | OmniboxSection::Recent
    )
}
