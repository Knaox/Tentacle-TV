//! Un bloc CLIQUABLE par le geste `open` de sa vue (toute la bannière, toute la ligne).
use gpui::{Context, Div, Stateful, prelude::*};
use tentacle_client::ViewAction;

use crate::pane::Pane;

impl Pane {
    /// Rend un bloc cliquable par son geste `open` (toute la bannière, toute la ligne).
    pub(crate) fn clickable(
        &mut self,
        block: Stateful<Div>,
        scope: &str,
        open: Option<&ViewAction>,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let Some(open) = open.filter(|open| !open.disabled) else {
            return block;
        };
        let (open, scope, aimed) = (open.clone(), scope.to_owned(), open.clone());
        block
            .cursor_pointer()
            .on_hover(cx.listener(move |pane, hovered: &bool, _, cx| {
                if *hovered {
                    pane.aim(Some(&aimed), cx);
                }
            }))
            .on_click(cx.listener(move |pane, _, _, cx| {
                pane.act(&open, &scope, Default::default(), None, cx);
            }))
    }
}
