//! Une valeur de mpv (`mpv_node`) recopiée en Rust : la liste des pistes, les paramètres
//! vidéo, l'état du cache se lisent en un bloc, une fois sortis de la mémoire de mpv.

use std::ffi::CStr;

use super::ffi;

#[derive(Clone, Debug, Default, PartialEq)]
pub enum Node {
    #[default]
    None,
    Str(String),
    Flag(bool),
    Int(i64),
    Double(f64),
    Array(Vec<Node>),
    Map(Vec<(String, Node)>),
}

impl Node {
    /// Recopie un `mpv_node` (la mémoire reste à mpv : l'appelant la libère).
    ///
    /// # Safety
    /// `node` doit être un `mpv_node` valide rendu par libmpv.
    pub unsafe fn copy_from(node: &ffi::mpv_node) -> Self {
        unsafe {
            match node.format {
                ffi::MPV_FORMAT_STRING => Node::Str(cstring(node.u.string)),
                ffi::MPV_FORMAT_FLAG => Node::Flag(node.u.flag != 0),
                ffi::MPV_FORMAT_INT64 => Node::Int(node.u.int64),
                ffi::MPV_FORMAT_DOUBLE => Node::Double(node.u.double_),
                ffi::MPV_FORMAT_NODE_ARRAY => Node::Array(list(node.u.list).into_iter().map(|(_, v)| v).collect()),
                ffi::MPV_FORMAT_NODE_MAP => Node::Map(list(node.u.list)),
                _ => Node::None,
            }
        }
    }

    pub fn get(&self, key: &str) -> Option<&Node> {
        match self {
            Node::Map(entries) => entries.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    pub fn str(&self, key: &str) -> Option<String> {
        match self.get(key)? {
            Node::Str(s) => Some(s.clone()),
            _ => None,
        }
    }

    pub fn f64(&self, key: &str) -> Option<f64> {
        self.get(key)?.as_f64()
    }

    pub fn flag(&self, key: &str) -> Option<bool> {
        match self.get(key)? {
            Node::Flag(b) => Some(*b),
            _ => None,
        }
    }

    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Node::Double(d) => Some(*d),
            Node::Int(i) => Some(*i as f64),
            _ => None,
        }
    }

    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Node::Int(i) => Some(*i),
            Node::Double(d) => Some(*d as i64),
            _ => None,
        }
    }

    pub fn items(&self) -> &[Node] {
        match self {
            Node::Array(items) => items,
            _ => &[],
        }
    }
}

unsafe fn cstring(p: *const std::ffi::c_char) -> String {
    if p.is_null() {
        return String::new();
    }
    unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned()
}

unsafe fn list(l: *const ffi::mpv_node_list) -> Vec<(String, Node)> {
    if l.is_null() {
        return Vec::new();
    }
    let l = unsafe { &*l };
    let mut out = Vec::with_capacity(l.num.max(0) as usize);
    for i in 0..l.num.max(0) as usize {
        let value = unsafe { Node::copy_from(&*l.values.add(i)) };
        let key = if l.keys.is_null() {
            String::new()
        } else {
            unsafe { cstring(*l.keys.add(i)) }
        };
        out.push((key, value));
    }
    out
}

/// Les propriétés en BLOC déjà vues : mpv compare ses blocs champ à champ, et un champ `NaN`
/// (`par` de `video-target-params`) n'est jamais égal à lui-même — la propriété « changeait »
/// à chaque image, vingt-quatre fois par seconde (vu à la trace le 14/11).
#[derive(Default)]
pub struct SeenBlocks(std::collections::HashMap<String, String>);

impl SeenBlocks {
    /// Cette valeur diffère-t-elle de la dernière vue sous ce nom ? Une valeur simple : toujours oui.
    pub fn changed(&mut self, name: &str, value: &Node) -> bool {
        if !matches!(value, Node::Map(_)) {
            return true;
        }
        let shape = format!("{value:?}");
        self.0.insert(name.to_owned(), shape.clone()).as_ref() != Some(&shape)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_block_repeated_with_a_nan_field_has_not_changed() {
        let block = |gamma: &str| {
            Node::Map(vec![
                ("gamma".to_owned(), Node::Str(gamma.to_owned())),
                ("par".to_owned(), Node::Double(f64::NAN)),
            ])
        };
        let mut seen = SeenBlocks::default();
        assert!(seen.changed("video-target-params", &block("bt.1886")));
        assert!(
            !seen.changed("video-target-params", &block("bt.1886")),
            "le NaN ne compte pas"
        );
        assert!(seen.changed("video-target-params", &block("pq")));
        // Une valeur simple remonte toujours (la position, la pause).
        assert!(seen.changed("pause", &Node::Flag(true)));
        assert!(seen.changed("pause", &Node::Flag(true)));
    }
}
