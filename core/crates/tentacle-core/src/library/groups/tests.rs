//! La parité des groupes, PAR LA PORTE (cas communs de `core/parity/library/`).

use crate::library::testing::assert_door_parity;

#[test]
fn library_groups_match_the_typescript_rule() {
    assert_door_parity("libraryGroupCandidates", "library-group-candidates.cases.json", 20);
    assert_door_parity("libraryGroupsFromCounts", "library-groups-from-counts.cases.json", 12);
}

#[test]
fn list_groups_match_the_typescript_rule() {
    assert_door_parity("groupItems", "group-items.cases.json", 10);
    assert_door_parity("groupTitle", "group-title.cases.json", 25);
}
