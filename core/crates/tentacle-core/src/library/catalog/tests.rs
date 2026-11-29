//! La parité du catalogue, PAR LA PORTE (cas communs de `core/parity/library/`).

use crate::library::testing::assert_door_parity;

#[test]
fn the_catalog_requests_match_the_typescript_rule() {
    assert_door_parity("catalogRequest", "catalog-request.cases.json", 14);
    assert_door_parity("catalogPage", "catalog-page.cases.json", 2);
    assert_door_parity("catalogNextPage", "catalog-next-page.cases.json", 8);
}
