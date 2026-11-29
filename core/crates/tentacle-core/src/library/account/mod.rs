//! LES DONNÉES DU COMPTE — ce que le compte a fait de ses titres : Ma liste
//! et son avancement (`watchlist`). Les ÉCRITURES (favori, vu, note, Ma
//! liste) attendent le client Jellyfin authentifié du socle.

pub mod door;
#[cfg(test)]
mod tests;
pub mod watchlist;
pub mod watchlist_fate;
