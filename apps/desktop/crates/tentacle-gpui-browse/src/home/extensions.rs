//! CE QUE LES EXTENSIONS POSENT SUR L'ACCUEIL : une rangée comme les autres, à la place que le compte lui a donnée
//! (« Accueil et découverte »). Réglée, elle est dans la liste du moteur (`HomeRowSource::Extension`) ou parmi les
//! éteintes ; jamais réglée, elle vient après toutes les autres. L'extension dessine, elle se tait quand elle n'a
//! rien à dire.
use gpui::{App, Div, Window, div, prelude::*, px};
use tentacle_client::HomeRowModel;
use tentacle_gpui_kit::view_slot::{self, ExtensionSlot};
use tentacle_gpui_kit::{bench, rail};

/// Celles que le compte a réglées, montrées ou non.
pub(super) fn settled(rows: &[HomeRowModel], off: &[String]) -> Vec<String> {
    let placed = rows.iter().filter_map(|row| row.extension.as_ref());
    placed.chain(off).cloned().collect()
}

/// Celles qui ont une vue pour l'accueil et que personne n'a réglées, dans l'ordre des extensions. PUR.
fn unsettled(on_home: Vec<String>, settled: &[String]) -> Vec<String> {
    on_home.into_iter().filter(|plugin| !settled.contains(plugin)).collect()
}

/// La rangée de cette extension ; rien si elle n'a rien à dire, ou n'est plus là.
pub(super) fn row(plugin: &str, window: &mut Window, cx: &mut App) -> Option<Div> {
    let slot = view_slot::render(view_slot::EXTENSION, &ExtensionSlot::home(plugin), window, cx)?;
    Some(
        div()
            .relative()
            .children(bench::probe(format!("rail.extension:{plugin}")))
            .pl(rail::GUTTER_LEFT)
            .pr(rail::GUTTER_RIGHT)
            .mb(px(rail::ROW_FOOT))
            .child(slot),
    )
}

/// Après toutes les autres, celles que personne n'a réglées.
pub(super) fn rest(settled: &[String], window: &mut Window, cx: &mut App) -> Vec<Div> {
    let plugins = unsettled(view_slot::on_home(cx), settled);
    plugins.iter().filter_map(|plugin| row(plugin, window, cx)).collect()
}

#[cfg(test)]
mod tests {
    use super::unsettled;

    #[test]
    fn a_settled_extension_never_comes_back_at_the_end() {
        let all = || vec!["a".to_owned(), "b".to_owned()];
        assert_eq!(unsettled(all(), &[]), all());
        assert_eq!(unsettled(all(), &["a".to_owned()]), ["b"]);
        assert!(unsettled(all(), &all()).is_empty());
    }
}
