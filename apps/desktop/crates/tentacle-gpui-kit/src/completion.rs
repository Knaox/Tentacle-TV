//! Tab COMPLÈTE une barre de recherche — la suite grisée après la saisie (l'omnibox de Tentacle), la suggestion
//! d'Octave ; sans rien à prendre, Tab garde son rôle (le contrôle suivant).
//!
//! Pourquoi pas un `key_down` : GPUI joue les LIAISONS de touches avant les écouteurs de touche
//! (`Window::dispatch_key_event`), et une liaison sans contexte compte comme la plus profonde (`Keymap::binding_enabled`) :
//! Tab devient `focus::FocusNext` (le champ d'une ligne le laisse passer : `IndentInline` → `propagate`), dont
//! l'écouteur global déplace le focus — un `key_down`, même en capture, ne le voyait jamais (retour de Damien du
//! 06/12). La barre écoute donc l'ACTION `FocusNext` sur un parent du champ : les écouteurs d'éléments passent avant
//! l'écouteur global ; sans rien à compléter, elle rend la main (`cx.propagate()`) et le focus avance.
//!
//! ```ignore
//! div().key_context(completion::CONTEXT)
//!     .on_action(cx.listener(|view, _: &focus::FocusNext, window, cx| {
//!         match completion::completed(&value, at_end, rest.as_deref()) { Some(full) => …, None => cx.propagate() }
//!     }))
//! ```

/// Le contexte de clavier d'une barre qui complète (posé sur le parent qui écoute `FocusNext`).
pub const CONTEXT: &str = "SearchCompletion";

/// La saisie complétée, si Tab la complète : une suite proposée, et le curseur au BOUT de la saisie (au milieu, la
/// suite ne prolonge pas ce qui est sous le curseur). Sinon rien : Tab garde son rôle.
pub fn completed(value: &str, at_end: bool, rest: Option<&str>) -> Option<String> {
    let rest = rest.filter(|rest| !rest.is_empty() && at_end)?;
    Some(format!("{value}{rest}"))
}

#[cfg(test)]
#[path = "completion_tests.rs"]
mod dispatch_tests;

#[cfg(test)]
mod tests {
    use super::completed;

    #[test]
    fn tab_prend_la_suite_proposee_seulement_curseur_au_bout() {
        assert_eq!(
            completed("stra", true, Some("nger Things")).as_deref(),
            Some("stranger Things")
        );
        assert_eq!(completed("stra", false, Some("nger Things")), None);
        assert_eq!(completed("stra", true, None), None);
        assert_eq!(completed("stra", true, Some("")), None);
    }
}
