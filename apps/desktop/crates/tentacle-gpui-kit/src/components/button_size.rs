//! Les trois TAILLES d'un bouton.

/// `.btn.sm` (36), `.btn` (44), `.btn.big` (52).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonSize {
    Small,
    #[default]
    Medium,
    Large,
}

pub(super) struct Metrics {
    pub(super) height: f32,
    pub(super) padding: f32,
    pub(super) gap: f32,
    pub(super) font: f32,
    pub(super) icon: f32,
}

impl ButtonSize {
    pub(super) fn metrics(self) -> Metrics {
        // (hauteur, côté, écart, corps, icône)
        let (height, padding, gap, font, icon) = match self {
            Self::Small => (36.0, 14.0, 7.0, 13.5, 17.0),
            Self::Medium => (44.0, 20.0, 9.0, 15.0, 19.0),
            Self::Large => (52.0, 26.0, 10.0, 16.0, 22.0),
        };
        Metrics {
            height,
            padding,
            gap,
            font,
            icon,
        }
    }
}
