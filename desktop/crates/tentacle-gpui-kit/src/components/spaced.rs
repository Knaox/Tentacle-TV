//! UN TEXTE ESPACÉ (`letter-spacing` du CSS), en élément : il prend TOUT du style hérité de son
//! parent (police, taille, graisse, couleur, interligne) et n'ajoute que l'interlettrage, en em —
//! `div().text_size(px(12.0)).text_color(c).child(spaced("SURTITRE", 0.06))`. Une seule ligne,
//! jamais coupée. Comme `tracked` (la ligne mise en forme par le système, crénage gardé, chaque
//! glyphe décalé de `rang × interlettrage`, le dernier compris), mais sans fenêtre à la
//! construction : la mise en forme se fait à la mise en page, où le style hérité est connu.
use gpui::{
    App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement, LayoutId, Pixels, ShapedLine,
    SharedString, Size, Style, Window, point, px,
};

/// `text` espacé de `em` (0,06 : `.ui-eyebrow`).
pub fn spaced(text: impl Into<SharedString>, em: f32) -> Spaced {
    Spaced { text: text.into(), em }
}

pub struct Spaced {
    text: SharedString,
    em: f32,
}

pub struct Laid {
    line: ShapedLine,
    tracking: Pixels,
    size: Pixels,
    line_height: Pixels,
    color: gpui::Hsla,
}

impl IntoElement for Spaced {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for Spaced {
    type RequestLayoutState = Laid;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let style = window.text_style();
        let rem = window.rem_size();
        let size = style.font_size.to_pixels(rem);
        let line_height = style.line_height_in_pixels(rem);
        let run = style.to_run(self.text.len());
        let line = window.text_system().shape_line(self.text.clone(), size, &[run], None);
        let tracking = size * self.em;
        let width = (line.width + tracking * self.text.chars().count() as f32).max(px(0.0));
        let layout = Style {
            size: Size {
                width: width.into(),
                height: line_height.into(),
            },
            flex_shrink: 0.0,
            ..Style::default()
        };
        let id = window.request_layout(layout, [], cx);
        (
            id,
            Laid {
                line,
                tracking,
                size,
                line_height,
                color: style.color,
            },
        )
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _laid: &mut Self::RequestLayoutState,
        _window: &mut Window,
        _cx: &mut App,
    ) -> Self::PrepaintState {
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        laid: &mut Self::RequestLayoutState,
        _prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        _cx: &mut App,
    ) {
        let line = &laid.line;
        // La ligne de base au milieu de l'interligne, comme une ligne de texte de GPUI.
        let top = (laid.line_height - line.ascent - line.descent) / 2.0;
        let baseline = bounds.origin.y + top + line.ascent;
        for shaped in &line.runs {
            for glyph in &shaped.glyphs {
                let rank = self.text[..glyph.index.min(self.text.len())].chars().count() as f32;
                let origin = point(
                    bounds.origin.x + glyph.position.x + laid.tracking * rank,
                    baseline + glyph.position.y,
                );
                let _ = window.paint_glyph(origin, shaped.font_id, glyph.id, laid.size, laid.color);
            }
        }
    }
}
