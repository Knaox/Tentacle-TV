//! L'INDEX du « Jellyfin local » : ce que la base dit des titres GARDÉS (fichier complet) par le
//! compte qui voit le hors ligne — leur place (série, saison, numéros) et leur état de visionnage
//! LOCAL (position, vu, date de la dernière écriture).

use rusqlite::{Connection, params};

use crate::offline::engine::db::DbResult;

/// Un titre gardé, tel que la base le connaît.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Kept {
    pub item_id: String,
    /// `movie` ou `episode` (valeurs de la base).
    pub kind: String,
    pub series_id: Option<String>,
    pub season_id: Option<String>,
    pub title: Option<String>,
    pub series_name: Option<String>,
    pub runtime_ticks: Option<i64>,
    pub index_number: Option<i64>,
    pub parent_index_number: Option<i64>,
    pub position_ticks: i64,
    pub played: bool,
    /// La dernière écriture de la progression (millisecondes UTC) ; `None` : jamais lu ici.
    pub updated_at: Option<i64>,
}

impl Kept {
    pub fn is_episode(&self) -> bool {
        self.kind == "episode"
    }
}

/// Les titres complets revendiqués par `user_id`, un par titre, dans l'ordre de diffusion.
pub fn kept_items(db: &Connection, user_id: &str) -> DbResult<Vec<Kept>> {
    let mut statement = db.prepare(
        "SELECT m.item_id, m.kind, m.series_id, m.season_id, m.title, m.series_name, m.runtime_ticks,
                m.index_number, m.parent_index_number,
                COALESCE(p.position_ticks, 0) AS position_ticks, COALESCE(p.played, 0) AS played,
                p.updated_at AS updated_at
         FROM item_meta m
         JOIN files f ON f.item_id = m.item_id AND f.status = 'complete'
         JOIN claims c ON c.file_id = f.id AND c.jellyfin_user_id = ?1
         LEFT JOIN playback_state p ON p.jellyfin_user_id = ?1 AND p.item_id = m.item_id
         GROUP BY m.item_id
         ORDER BY COALESCE(m.series_name, m.title), m.parent_index_number, m.index_number, m.item_id",
    )?;
    statement
        .query_map(params![user_id], |row| {
            Ok(Kept {
                item_id: row.get("item_id")?,
                kind: row.get("kind")?,
                series_id: row.get("series_id")?,
                season_id: row.get("season_id")?,
                title: row.get("title")?,
                series_name: row.get("series_name")?,
                runtime_ticks: row.get("runtime_ticks")?,
                index_number: row.get("index_number")?,
                parent_index_number: row.get("parent_index_number")?,
                position_ticks: row.get("position_ticks")?,
                played: row.get::<_, i64>("played")? != 0,
                updated_at: row.get("updated_at")?,
            })
        })?
        .collect()
}
