//! CE QUI EST DÉJÀ LÀ, rangé : la règle est au moteur, la même que sur mobile ; ici, les noms de ses tris.
use tentacle_client::OfflineListEntry;
use tentacle_core::offline::shelf::kept;

pub use tentacle_core::offline::shelf::kept::{KeptSeries, Model};

/// L'ordre des affiches.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sort {
    #[default]
    Name,
    /// Les plus gros d'abord : pour faire de la place.
    Size,
    /// Les derniers arrivés d'abord.
    Recent,
}

impl Sort {
    pub const ALL: [(Self, &'static str, &'static str); 3] = [
        (Self::Name, "name", "mueDownloads:sortName"),
        (Self::Recent, "recent", "mueDownloads:sortRecent"),
        (Self::Size, "size", "mueDownloads:sortSize"),
    ];

    pub fn code(self) -> &'static str {
        Self::ALL
            .iter()
            .find(|(sort, ..)| *sort == self)
            .map_or("name", |(_, code, _)| code)
    }

    pub fn parse(code: &str) -> Self {
        Self::ALL
            .iter()
            .find(|(_, known, _)| *known == code)
            .map_or(Self::Name, |(sort, ..)| *sort)
    }
}

impl From<Sort> for kept::Sort {
    fn from(sort: Sort) -> Self {
        match sort {
            Sort::Name => Self::Name,
            Sort::Size => Self::Size,
            Sort::Recent => Self::Recent,
        }
    }
}

pub fn of(entries: &[OfflineListEntry], sort: Sort) -> Model {
    kept::of(entries, sort.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_order_comes_back_from_its_name() {
        assert_eq!(Sort::parse(Sort::Size.code()), Sort::Size);
        assert_eq!(Sort::parse("autre"), Sort::Name);
    }
}
