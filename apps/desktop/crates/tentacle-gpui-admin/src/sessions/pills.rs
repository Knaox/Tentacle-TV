//! Les gestes d'une carte (`ActionPill.tsx`, `ConfirmButton.tsx`, `CommandStatus.tsx`) : la pilule
//! qui dit où en est sa commande (en cours, faite, refusée), l'arrêt confirmé dans une bulle, et
//! l'état de lecture qui suit la commande jusqu'à ce que l'instantané en montre l'effet.
use gpui::{
    App, ClickEvent, Div, FontWeight, InteractiveElement, ParentElement, Rgba, SharedString, Stateful,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use tentacle_client::{AdminButtonStatus, AdminCommandKind, AdminFeedback, AdminFeedbackPhase};
use tentacle_gpui_kit::components::Titled as _;
use tentacle_gpui_kit::{Icon, icon, t, theme};

/// Les tons de `ActionPill.tsx` (« Message », marque, vient avec le compositeur).
#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PillTone {
    Neutral,
    Brand,
    Danger,
    DangerSolid,
}

/// Une pilule d'action (`btn` / `btn-sm`) ; son état remplace icône et libellé.
#[allow(clippy::too_many_arguments)]
pub fn action_pill(
    id: impl Into<gpui::ElementId>,
    glyph: Option<Icon>,
    label: String,
    tone: PillTone,
    status: AdminButtonStatus,
    small: bool,
    labels: (Option<String>, Option<String>, Option<String>),
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let p = theme::palette();
    let (busy_label, done_label, error_label) = labels;
    let (fill, hover, ink): (Rgba, Rgba, Rgba) = match status {
        AdminButtonStatus::Done => (p.status_success_bg, p.status_success_bg, p.status_success_fg),
        AdminButtonStatus::Error => (p.status_error_bg, p.status_error_bg, p.status_error_fg),
        _ => match tone {
            PillTone::Neutral => (p.cta_secondary_bg, p.cta_secondary_bg_hover, p.cta_secondary_fg),
            PillTone::Brand => (p.accent_soft, p.accent_soft, p.accent),
            PillTone::Danger | PillTone::DangerSolid => (p.danger_surface, p.danger_surface_hover, p.status_error_fg),
        },
    };
    let (shown, text) = match status {
        AdminButtonStatus::Busy => (Some(Icon::CircleNotchBold), busy_label.unwrap_or_else(|| label.clone())),
        AdminButtonStatus::Done => (Some(Icon::CheckBold), done_label.unwrap_or_else(|| label.clone())),
        AdminButtonStatus::Error => (
            Some(Icon::WarningCircleBold),
            error_label.unwrap_or_else(|| label.clone()),
        ),
        AdminButtonStatus::Idle => (glyph, label),
    };
    let icon_ink = if tone == PillTone::Neutral && matches!(status, AdminButtonStatus::Idle | AdminButtonStatus::Busy) {
        p.text_secondary
    } else {
        ink
    };
    let busy = status == AdminButtonStatus::Busy;
    let pill = div()
        .id(id)
        .h(px(if small { 32.0 } else { 40.0 }))
        .px(px(if small { 13.0 } else { 18.0 }))
        .flex()
        .flex_none()
        .items_center()
        .gap(px(if small { 6.0 } else { 8.0 }))
        .rounded(theme::RADIUS_PILL)
        .bg(fill)
        .hover(move |style| style.bg(hover))
        .text_size(px(if small { 13.0 } else { 14.0 }))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(ink)
        .cursor_pointer();
    let pill = if tone == PillTone::DangerSolid {
        pill.border_1().border_color(p.status_error)
    } else {
        pill
    };
    pill.children(shown.map(|glyph| icon(glyph, px(16.0), icon_ink)))
        .child(text)
        .on_click(move |event, window, cx| {
            if !busy {
                on_click(event, window, cx);
            }
        })
}

/// Ce qu'un geste à icône risque : rien, ou une lecture arrêtée (rouge au survol).
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Reach {
    Plain,
    Danger,
}

/// Un geste réduit à son icône (`.btn.r.sm.no`, 36) ; son nom au survol, et où en est sa commande.
pub fn icon_action(
    id: String,
    glyph: Icon,
    label: String,
    reach: Reach,
    status: AdminButtonStatus,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let p = theme::palette();
    let (glyph, ink) = match status {
        AdminButtonStatus::Busy => (Icon::CircleNotchBold, p.text_secondary),
        AdminButtonStatus::Done => (Icon::CheckBold, p.status_success_fg),
        AdminButtonStatus::Error => (Icon::WarningCircleBold, p.status_error_fg),
        AdminButtonStatus::Idle => (glyph, p.text_primary),
    };
    let busy = status == AdminButtonStatus::Busy;
    let hover = if reach == Reach::Danger {
        p.danger_surface
    } else {
        p.fill_subtle
    };
    div()
        .id(SharedString::from(id.clone()))
        .relative()
        .children(tentacle_gpui_kit::bench::probe(id))
        .size(px(36.0))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_PILL)
        .cursor_pointer()
        .hover(move |style| style.bg(hover))
        .title(label)
        .child(icon(glyph, px(17.0), ink))
        .on_click(move |event, window, cx| {
            if !busy {
                on_click(event, window, cx);
            }
        })
}

/// L'état de lecture sous la barre, ou la commande en cours (« Pause demandée… », « L'appareil tarde »).
pub fn command_status(is_paused: bool, feedback: Option<AdminFeedback>) -> Div {
    let p = theme::palette();
    let command = feedback.filter(|feedback| feedback.command != AdminCommandKind::Message);
    let requested = |command: AdminCommandKind| match command {
        AdminCommandKind::Pause => "sessions:pauseRequested",
        AdminCommandKind::Unpause => "sessions:resumeRequested",
        _ => "sessions:stopRequested",
    };
    let state = if is_paused {
        t!("sessions:paused")
    } else {
        t!("sessions:playing")
    };
    let (glyph, ink, text, strong) = match command.map(|feedback| (feedback.command, feedback.phase)) {
        Some((command, AdminFeedbackPhase::Sending | AdminFeedbackPhase::Waiting)) => {
            (Icon::CircleNotchBold, p.accent, t!(requested(command)), true)
        }
        Some((_, AdminFeedbackPhase::Late)) => (
            Icon::WarningCircleBold,
            p.status_warning_fg,
            t!("sessions:deviceLate"),
            true,
        ),
        Some((AdminCommandKind::Pause | AdminCommandKind::Unpause, AdminFeedbackPhase::Done)) => {
            (Icon::CheckBold, p.status_success_fg, state, true)
        }
        _ => (
            if is_paused { Icon::PauseFill } else { Icon::PlayFill },
            p.text_tertiary,
            state,
            false,
        ),
    };
    div()
        .flex()
        .items_center()
        .gap(px(if strong { 6.0 } else { 4.0 }))
        .text_color(ink)
        .when_strong(strong)
        .child(icon(glyph, px(12.0), ink))
        .child(text)
}

trait StrongExt {
    fn when_strong(self, strong: bool) -> Self;
}

impl StrongExt for Div {
    fn when_strong(self, strong: bool) -> Self {
        if strong {
            self.font_weight(FontWeight::MEDIUM)
        } else {
            self
        }
    }
}
