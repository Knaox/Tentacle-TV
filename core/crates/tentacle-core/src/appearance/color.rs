//! UNE COULEUR prête à peindre : sRGB, avec son opacité. Le moteur la calcule en flottants (le bureau la
//! prend telle quelle) ; par la porte elle s'écrit `#rrggbb`, ou `#rrggbbaa` si elle n'est pas opaque — ce
//! que React Native et CSS lisent sans calcul.
use serde::de::Error;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use ts_rs::TS;

#[derive(Clone, Copy, Debug, Default, PartialEq, TS)]
#[ts(export, rename = "AppearanceColor", type = "string")]
pub struct Srgb {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Srgb {
    pub const WHITE: Self = Self::hex(0xff_ffff);

    /// `#RRGGBB`, opaque.
    pub const fn hex(value: u32) -> Self {
        Self {
            r: ((value >> 16) & 0xff) as f32 / 255.0,
            g: ((value >> 8) & 0xff) as f32 / 255.0,
            b: (value & 0xff) as f32 / 255.0,
            a: 1.0,
        }
    }

    /// La même, à cette opacité.
    #[inline]
    pub const fn fade(self, a: f32) -> Self {
        Self { a, ..self }
    }

    /// Le milieu de deux couleurs, opaque.
    pub(super) fn middle(self, other: Self) -> Self {
        Self {
            r: (self.r + other.r) / 2.0,
            g: (self.g + other.g) / 2.0,
            b: (self.b + other.b) / 2.0,
            a: 1.0,
        }
    }

    /// En ligne droite vers `to` (`t` de 0 à 1), opaque.
    pub(super) fn line(self, to: Self, t: f32) -> Self {
        Self {
            r: self.r + (to.r - self.r) * t,
            g: self.g + (to.g - self.g) * t,
            b: self.b + (to.b - self.b) * t,
            a: 1.0,
        }
    }

    pub fn to_hex(self) -> String {
        let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        let [r, g, b, a] = [self.r, self.g, self.b, self.a].map(byte);
        if a == u8::MAX {
            format!("#{r:02x}{g:02x}{b:02x}")
        } else {
            format!("#{r:02x}{g:02x}{b:02x}{a:02x}")
        }
    }

    pub fn from_hex(text: &str) -> Option<Self> {
        let digits = text.strip_prefix('#')?;
        if !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let value = u32::from_str_radix(digits, 16).ok()?;
        match digits.len() {
            6 => Some(Self::hex(value)),
            8 => Some(Self::hex(value >> 8).fade((value & 0xff) as f32 / 255.0)),
            _ => None,
        }
    }
}

impl Serialize for Srgb {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_hex())
    }
}

impl<'de> Deserialize<'de> for Srgb {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        Self::from_hex(&text).ok_or_else(|| D::Error::custom("color"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_color_is_written_as_every_client_reads_it() {
        assert_eq!(Srgb::hex(0x7c3aed).to_hex(), "#7c3aed");
        assert_eq!(Srgb::WHITE.fade(0.5).to_hex(), "#ffffff80");
        for text in ["#7c3aed", "#0b0b0c1f"] {
            assert_eq!(Srgb::from_hex(text).map(Srgb::to_hex).as_deref(), Some(text));
        }
        for wrong in ["", "7c3aed", "#7c3ae", "#7c3aeg", "#+c3aed", "#7c3aed123"] {
            assert_eq!(Srgb::from_hex(wrong), None, "{wrong}");
        }
    }
}
