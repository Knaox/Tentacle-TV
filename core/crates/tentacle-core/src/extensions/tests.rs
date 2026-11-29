//! La parité du contrat des extensions, PAR LA PORTE : chaque règle rend ce
//! que rend le TypeScript, sur les cas communs de `core/parity/extensions/`.

use super::testing::assert_door_parity;

fn parity(kind: &str, at_least: usize) {
    assert_door_parity("extensions", kind, at_least);
}

#[test]
fn title_keys_and_the_title_source() {
    parity("titleKey", 4);
    parity("titleMediaType", 4);
    parity("parseTitleKey", 12);
    parity("titleProvider", 12);
    parity("seriesTitleKey", 8);
    parity("isTitleOrigin", 5);
}

#[test]
fn title_route_addresses() {
    parity("titleStateUrl", 4);
    parity("titleRequestUrl", 2);
    parity("titlesAccessUrl", 2);
    parity("myTitlesUrl", 4);
    parity("titleSeasonsUrl", 4);
    parity("titleGapsUrl", 4);
    parity("titleRequestBody", 4);
}

#[test]
fn title_answers_are_read_field_by_field() {
    parity("readTitleState", 20);
    parity("readTitleStates", 6);
    parity("readTitleRequestOutcome", 8);
    parity("readTitlesAccess", 6);
    parity("readMyTitles", 20);
    parity("withMyTitle", 3);
    parity("seasonRuns", 6);
    parity("readTitleSeasons", 12);
    parity("readTitleGaps", 6);
    parity("requestableGaps", 2);
}

#[test]
fn search_sources_and_their_addresses() {
    parity("shortPluginName", 8);
    parity("searchProviders", 10);
    parity("providerAccepts", 4);
    parity("providerUrl", 4);
    parity("personProviderUrl", 6);
    parity("collectionProviderUrl", 2);
    parity("isPluginActive", 5);
}

#[test]
fn search_answers_are_read_field_by_field() {
    parity("readExternalResponse", 20);
    parity("finalizeExternalResult", 4);
    parity("withoutLibraryTwins", 5);
}

#[test]
fn navigation_is_read_and_merged() {
    parity("readNavigationRoute", 5);
    parity("normalizeNavLabel", 12);
    parity("readNavigationDoc", 12);
    parity("isPluginNavHidden", 5);
    parity("mergeNavigation", 8);
}
