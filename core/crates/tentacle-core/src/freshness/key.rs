//! LE NOM d'une intention au tableau : `domaine.type`, et `domaine.type:valeur` quand un de ses champs
//! change ce dont elle parle (la rangée d'un accueil, la liste d'un compte, l'appel de musique).

use std::io::{self, Write};

use serde_json::Value;

use crate::door::Intent;

/// Une intention dont un champ (`row`, `row.kind`) fait partie du nom.
pub struct Split {
    pub key: &'static str,
    pub field: &'static str,
}

const fn split(key: &'static str, field: &'static str) -> Split {
    Split { key, field }
}

pub const SPLITS: &[Split] = &[
    split("library.homeRowCards", "row"),
    split("library.ficheRow", "row.kind"),
    split("library.userList", "list"),
    split("library.userListCards", "list"),
    split("library.userListPage", "list"),
    split("library.userListSeriesIds", "list"),
    split("library.wallList", "list"),
    split("accounts.prefRead", "document"),
    split("accounts.prefWrite", "document"),
    split("octave.music", "call"),
    split("octave.musicRows", "call"),
    split("octave.extension", "call"),
    split("octave.extensionRows", "call"),
    split("octave.entityView", "kind"),
    split("octave.orderSend", "write.kind"),
    split("octave.import", "op"),
    split("octave.kept", "what"),
];

/// Un même appel lit ou écrit selon son `op` (le partage d'une playlist, « Enrichir ») : « get » lit, le reste est un geste.
const OP: &str = "op";
const OP_READS: &str = "get";

/// Le nom d'une intention, et le même avec la valeur de son champ (si elle en a un au tableau).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IntentKey {
    pub name: String,
    pub narrowed: Option<String>,
    /// Son `op` en fait un geste.
    pub written: bool,
}

fn at<'a>(intent: &'a Value, path: &str) -> Option<&'a str> {
    path.split('.')
        .try_fold(intent, |value, step| value.get(step))
        .and_then(Value::as_str)
}

impl IntentKey {
    /// Du JSON que la porte a reçu ; `None` : ce n'est pas une intention.
    pub fn of_json(intent: &Value) -> Option<Self> {
        let name = format!("{}.{}", at(intent, "domain")?, at(intent, "type")?);
        let narrowed = SPLITS
            .iter()
            .find(|split| split.key == name)
            .and_then(|split| at(intent, split.field))
            .map(|value| format!("{name}:{value}"));
        let written = narrowed.is_some() && at(intent, OP).is_some_and(|op| op != OP_READS);
        Some(Self {
            name,
            narrowed,
            written,
        })
    }

    /// D'une intention typée (le bureau). Elle s'écrit seulement jusqu'à son `type` ; en entier si un de
    /// ses champs compte.
    pub fn of(intent: &Intent) -> Option<Self> {
        let mut head = Head::default();
        let _ = serde_json::to_writer(&mut head, intent);
        let name = head.name()?;
        if SPLITS.iter().any(|split| split.key == name) {
            return Self::of_json(&serde_json::to_value(intent).ok()?);
        }
        Some(Self {
            name,
            narrowed: None,
            written: false,
        })
    }

    /// La ligne la plus précise de `rows` : la valeur, puis le type, puis le domaine entier.
    pub fn find<'a, T>(&self, rows: &'a [T], key: impl Fn(&T) -> &'static str) -> Option<&'a T> {
        let row = |wanted: &str| rows.iter().find(|row| key(row) == wanted);
        self.narrowed
            .as_deref()
            .and_then(row)
            .or_else(|| row(&self.name))
            .or_else(|| row(self.name.split('.').next().unwrap_or_default()))
    }
}

/// Le début d'une intention écrite : `domain` puis `type` y viennent d'abord. Une grande intention (une
/// liste de titres) n'est pas écrite pour lire son nom.
#[derive(Default)]
struct Head(Vec<u8>);

const HEAD_MAX: usize = 160;

impl Head {
    fn name(&self) -> Option<String> {
        let text = std::str::from_utf8(&self.0).ok()?;
        let field = |name: &str| {
            let start = text.find(&format!("\"{name}\":\""))? + name.len() + 4;
            text[start..].split_once('"').map(|(value, _)| value)
        };
        Some(format!("{}.{}", field("domain")?, field("type")?))
    }
}

impl Write for Head {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if self.0.len() >= HEAD_MAX {
            return Err(io::ErrorKind::WriteZero.into());
        }
        let room = bytes.len().min(HEAD_MAX - self.0.len());
        // Coupé au milieu d'une lettre : le nom est déjà passé, mais le texte doit rester lisible.
        let taken = (0..=room).rev().find(|end| std::str::from_utf8(&bytes[..*end]).is_ok());
        self.0.extend_from_slice(&bytes[..taken.unwrap_or(0)]);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
