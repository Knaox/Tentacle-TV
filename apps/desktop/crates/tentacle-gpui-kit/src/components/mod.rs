//! Les COMPOSANTS communs, à l'habillage de la référence (`apps/web/src/theme/*.css`). Un écran
//! ne recopie jamais un composant : il manque ici → `besoins/socle.md`.
mod back;
mod button;
mod button_colors;
mod button_size;
mod check;
mod chip;
mod confirm;
pub mod dialog;
mod field;
pub mod float_bar;
mod floats;
pub mod glass_rail;
mod great_mascot;
mod hue_track;
mod icon_button;
mod input_tip;
mod link_field;
mod menu;
pub mod modal;
mod not_found;
mod opening;
mod page_problem;
mod page_search;
mod range;
mod rolling;
mod scroll_thumb;
mod search_field;
mod segmented;
mod select;
mod settings_shell;
mod skeleton;
/// La liste réordonnable au glisser-déposer.
pub mod sortable;
mod spaced;
mod spinner;
mod state;
mod surface_scope;
mod surfaces;
mod switch;
mod text_area;
mod title;
mod title_lines;
pub mod toast;
mod tooltip;
pub mod tracked;
mod trouble;

pub use crate::theme::TitleSize;
pub use back::{back_button, round_back};
pub use button::{Button, ButtonSize, ButtonVariant};
pub use check::{CheckRow, check, check_over_image, menu_check, radio};
pub use chip::{Chip, Tone, cap, tag};
pub use confirm::{ConfirmDialog, ConfirmSpec, confirm_dialog};
pub use field::{Field, FieldLook, InputEvent, InputState, ThemedInput, focus_on_press};
pub use floats::Floats;
pub use great_mascot::{GreatMascot, great_mascot};
pub use icon_button::IconButton;
pub use link_field::link_field;
pub use menu::{MenuItem, dropdown, dropdown_right, floating, menu, menu_label, menu_separator};
pub use not_found::not_found_body;
pub use page_problem::page_problem;
pub use page_search::focus_page_search;
pub use range::Range;
pub use rolling::rolling;
pub use scroll_thumb::{scroll_thumb, thumb_geometry};
pub use search_field::SearchField;
pub use segmented::Segmented;
pub use select::Select;
pub use settings_shell::{SettingsShell, ShellSection};
pub use skeleton::skeleton;
pub use sortable::Sortable;
pub use spaced::{Spaced, spaced};
pub use spinner::spinner;
pub use state::{ErrorState, empty_part, empty_state, error_state, loading_state};
pub use surface_scope::{SurfaceScope, on_surface, surface_scope};
pub use surfaces::{eyebrow, kbd, panel, panel_opaque, scrim, sheet, tile};
pub use switch::Switch;
pub use text_area::{TextArea, TextAreaState};
pub use title::{Title, title};
pub use tooltip::{Titled, clipped, tip};
pub use trouble::{GreatScene, SEA, great_scene, retry_note, server_silent, silence_told};

/// Pose les calques des composants (modales, avis) et leurs raccourcis.
pub(crate) fn install(cx: &mut gpui::App) {
    modal::install(cx);
    toast::install(cx);
}
