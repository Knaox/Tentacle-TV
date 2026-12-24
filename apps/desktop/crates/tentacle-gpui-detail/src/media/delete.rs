//! « PLUS D'ACTIONS » de la fiche — `libraryDelete/ItemMoreMenu.tsx`, `useItemDeletion.tsx`,
//! `DeleteTitlesDialog.tsx` : pour un compte qui peut supprimer, une capsule « ⋯ » ouvre un menu à une
//! ligne, « Supprimer de la bibliothèque » (danger) ; la confirmation dit le titre, l'avertissement
//! du disque (et ce qu'une série ou une saison emporte), « Annuler » / « Supprimer ». Supprimé : un
//! avis, et la fiche se quitte (l'historique, sinon l'accueil). Les droits, le relevé et la
//! suppression sont au moteur (`library.deletion`).
use gpui::{
    AppContext, Context, Div, IntoElement, MouseDownEvent, Render, SharedString, Stateful, Window, div, prelude::*, px,
};
use tentacle_client::{
    Client, DeletableEntry, DeletionAnswer, DeletionIntent, DeletionScope, DeletionSummary, FicheView, LibraryAnswer,
    LibraryIntent, Refused,
};
use tentacle_gpui_kit::components::{Button, ButtonVariant, MenuItem, dropdown, menu, modal, toast};
use tentacle_gpui_kit::engine::{self, QueryKey, Resource};
use tentacle_gpui_kit::theme::{self, Scope, TextScaleExt, scoped};
use tentacle_gpui_kit::{Icon, i18n, icon, route, t};

use super::MediaPage;
use super::actions::round;

/// `DELETABLE_TYPES`.
const DELETABLE: [&str; 4] = ["Movie", "Series", "Season", "Episode"];

async fn deletion(client: &Client, intent: DeletionIntent) -> Result<DeletionAnswer, Refused> {
    match client.ask(LibraryIntent::Deletion(intent)).await? {
        LibraryAnswer::Deletion(answer) => Ok(answer),
        _ => Err(Refused::internal()),
    }
}

/// `useItemDeletion` : le titre, s'il est supprimable par ce compte (droits quelque part, puis relevé).
async fn deletable(client: Client, item_id: String) -> Result<Option<DeletableEntry>, Refused> {
    match deletion(&client, DeletionIntent::Rights { library_id: None }).await {
        Ok(DeletionAnswer::Rights(view)) if view.allowed_somewhere => {}
        _ => return Ok(None),
    }
    let scope = DeletionScope::Ids {
        ids: vec![item_id.clone()],
    };
    match deletion(&client, DeletionIntent::Index { scope }).await {
        Ok(DeletionAnswer::Index(index)) => Ok(index.get(&item_id).filter(|entry| entry.can_delete).cloned()),
        _ => Ok(None),
    }
}

/// Le menu et ce que le compte peut supprimer, pour la fiche affichée.
pub struct DeleteState {
    asked_for: Option<String>,
    entry: Resource<Option<DeletableEntry>>,
    menu: bool,
}

impl Default for DeleteState {
    fn default() -> Self {
        Self {
            asked_for: None,
            entry: Resource::idle(),
            menu: false,
        }
    }
}

impl DeleteState {
    /// Ferme le menu ; vrai s'il était ouvert.
    pub fn close_menu(&mut self) -> bool {
        std::mem::take(&mut self.menu)
    }
}

impl MediaPage {
    pub(crate) fn ensure_deletion(&mut self, view: &FicheView, cx: &mut Context<Self>) {
        if !DELETABLE.contains(&view.kind.as_str())
            || super::state::offline(cx)
            || self.deletion.asked_for.as_deref() == Some(view.id.as_str())
        {
            return;
        }
        self.deletion.asked_for = Some(view.id.clone());
        let wanted = view.id.clone();
        self.deletion.entry = Resource::remembered(
            cx,
            QueryKey::new("detail.deletable", &wanted),
            |page| &mut page.deletion.entry,
            move |client| deletable(client, wanted),
        );
    }
}

/// Le rond « ⋯ » et son menu ; rien si le compte ne peut pas supprimer ce titre.
pub fn more(page: &MediaPage, view: &FicheView, cx: &mut Context<MediaPage>) -> Option<Div> {
    if super::state::offline(cx) {
        return None;
    }
    let entry = page.deletion.entry.get().cloned().flatten()?;
    let open = page.deletion.menu;
    let trigger = round(
        "detail.more",
        Icon::DotsThree,
        open,
        i18n::tr("libraryDelete:moreActions"),
    )
    .on_click(cx.listener(|page, _, _, cx| {
        page.deletion.menu = !page.deletion.menu;
        cx.notify();
    }));
    let name = view.name.clone();
    let item = MenuItem::new("detail.more.delete", i18n::tr("libraryDelete:deleteFromLibrary"))
        .icon(Icon::Trash)
        .danger()
        .on_click(cx.listener(move |page, _, _, cx| {
            page.deletion.menu = false;
            cx.notify();
            let (entry, name) = (entry.clone(), name.clone());
            modal::open(cx, 520.0, move |_, cx| cx.new(|_| Confirm::new(entry, name)).into());
        }));
    // Un menu se dessine après l'arbre : sur une scène sombre, il emporte ses couleurs avec lui.
    let list = move || menu().min_w(px(240.0)).child(item);
    let list = if theme::reads_light() {
        list().into_any_element()
    } else {
        scoped(Scope::Dark, list).into_any_element()
    };
    let close = cx.listener(|page: &mut MediaPage, _: &MouseDownEvent, _, cx| {
        page.deletion.menu = false;
        cx.notify();
    });
    Some(dropdown("detail.more.menu", open, trigger, list, close))
}

/// La confirmation (`DeleteTitlesDialog`, un titre).
struct Confirm {
    entry: DeletableEntry,
    name: String,
    running: bool,
    failed: bool,
}

impl Confirm {
    fn new(entry: DeletableEntry, name: String) -> Self {
        Self {
            entry,
            name,
            running: false,
            failed: false,
        }
    }

    fn run(&mut self, cx: &mut Context<Self>) {
        if self.running {
            return;
        }
        self.running = true;
        self.failed = false;
        cx.notify();
        let client = engine::client(cx);
        let ids = vec![self.entry.id.clone()];
        cx.spawn(async move |confirm, cx| {
            let summary: Option<DeletionSummary> = match deletion(&client, DeletionIntent::Run { ids: Some(ids) }).await
            {
                Ok(DeletionAnswer::Run(summary)) => Some(summary),
                _ => None,
            };
            confirm
                .update(cx, |confirm, cx| {
                    confirm.running = false;
                    match summary {
                        Some(summary) if !summary.removed.is_empty() => {
                            toast::show(cx, t!("libraryDelete:deletedOne", name = confirm.name.clone()));
                            modal::close(cx);
                            if !route::back(cx) {
                                route::replace("/", cx);
                            }
                        }
                        _ => confirm.failed = true,
                    }
                    cx.notify();
                })
                .ok();
        })
        .detach();
    }
}

impl Render for Confirm {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let takes_children = matches!(self.entry.r#type.as_str(), "Series" | "Season");
        let warning = div()
            .mt(px(16.0))
            .flex()
            .gap(px(12.0))
            .rounded(theme::RADIUS_XL)
            .bg(p.danger_surface)
            .p(px(14.0))
            .child(
                div()
                    .mt(px(2.0))
                    .child(icon(Icon::WarningCircle, px(20.0), p.status_error_fg)),
            )
            .child(
                div()
                    .flex_1()
                    .text_size(px(14.0))
                    .line_height(px(22.75))
                    .text_color(p.text_primary)
                    .child(
                        div()
                            .font_weight(theme::WEIGHT_SEMIBOLD)
                            .child(i18n::tr("libraryDelete:diskWarning")),
                    )
                    .when(takes_children, |text| {
                        text.child(
                            div()
                                .mt(px(4.0))
                                .text_color(p.text_secondary)
                                .child(i18n::tr("libraryDelete:seriesNote")),
                        )
                    })
                    .when(self.failed, |text| {
                        text.child(
                            div()
                                .mt(px(4.0))
                                .text_color(p.status_error_fg)
                                .child(t!("libraryDelete:failed", count = 1)),
                        )
                    }),
            );
        let buttons: Stateful<Div> = div()
            .id("detail.delete.buttons")
            .mt(px(24.0))
            .flex()
            .justify_end()
            .gap(px(8.0))
            .child(
                Button::new("detail.delete.cancel", i18n::tr("libraryDelete:cancel"))
                    .variant(ButtonVariant::Ghost)
                    .on_click(|_, _, cx| modal::close(cx)),
            )
            .child(
                Button::new("detail.delete.confirm", t!("libraryDelete:confirm", count = 1))
                    .variant(ButtonVariant::Danger)
                    .disabled(self.running)
                    .on_click(cx.listener(|confirm, _, _, cx| confirm.run(cx))),
            );
        div()
            .p(px(24.0))
            .child(
                div()
                    .text_scale(theme::HEADING_2)
                    .text_color(p.text_primary)
                    .child(SharedString::from(t!(
                        "libraryDelete:confirmTitleOne",
                        name = self.name.clone()
                    ))),
            )
            .child(warning)
            .child(buttons)
    }
}
