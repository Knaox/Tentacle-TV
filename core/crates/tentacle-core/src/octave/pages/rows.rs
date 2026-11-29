//! Les rangées d'une liste mêlée à ses attentes (`mergeLiked`, `mergePlaylist`), en réponse de page.

use super::PageTold;

pub(super) fn rows(rows: Vec<serde_json::Value>) -> PageTold {
    PageTold {
        liked_rows: Some(Box::new(rows)),
        ..PageTold::default()
    }
}
