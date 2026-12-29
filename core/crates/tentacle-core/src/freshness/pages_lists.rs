//! Ce que les pages gardées (`pages.rs`) savent d'UNE liste, sous quelque vue que ce soit : une playlist par son identifiant,
//! « liked ».

use rusqlite::params;

use super::pages::{current_build, owner};
use crate::context::CoreContext;

/// La page de cette liste (une playlist par son identifiant, « liked ») est-elle gardée, sous quelque vue que ce soit ? Son
/// seul tri ne suffit pas à la montrer.
pub(crate) fn seen_list(context: &CoreContext, list: &str) -> bool {
    let sql = "SELECT EXISTS (SELECT 1 FROM pages_kept WHERE owner = ?1 AND question NOT GLOB '*\"listPrefs\"*'
                   AND build IN ('', ?4) AND (instr(question, ?2) > 0 OR instr(question, ?3) > 0))";
    let (named, keyed) = (format!("\"{list}\""), format!("\"playlist:{list}\""));
    let build = current_build(context);
    owner(context).is_some_and(|owner| {
        let found = context
            .storage
            .run(|db| db.query_row(sql, params![owner, named, keyed, build], |row| row.get(0)));
        found.unwrap_or(false)
    })
}

/// Cette liste n'existe plus : aucune de ses pages ne se montre encore.
pub(crate) fn drop_list(context: &CoreContext, list: &str) {
    let sql = "DELETE FROM pages_kept WHERE owner = ?1 AND (instr(question, ?2) > 0 OR instr(question, ?3) > 0)";
    let (named, keyed) = (format!("\"{list}\""), format!("\"playlist:{list}\""));
    if let Some(owner) = owner(context) {
        let _ = context.storage.run(|db| db.execute(sql, params![owner, named, keyed]));
    }
}

/// Cette séance a-t-elle des pages gardées ?
pub(crate) fn any(context: &CoreContext) -> bool {
    let sql = "SELECT EXISTS (SELECT 1 FROM pages_kept WHERE owner = ?1)";
    owner(context).is_some_and(|owner| {
        let found = context
            .storage
            .run(|db| db.query_row(sql, params![owner], |row| row.get(0)));
        found.unwrap_or(false)
    })
}
