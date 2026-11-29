//! La parité des pannes et de la connectivité, PAR LA PORTE.

use crate::library::testing::assert_door_parity;

#[test]
fn connectivity_matches_the_typescript_rule() {
    assert_door_parity("connectivityCase", "connectivity-case.cases.json", 6);
    assert_door_parity("connectivityNotice", "connectivity-notice.cases.json", 20);
    assert_door_parity("connectivityEpisode", "connectivity-episode.cases.json", 4);
}

#[test]
fn jellyfin_outage_matches_the_typescript_rule() {
    assert_door_parity("jellyfinHealthReceived", "jellyfin-health-received.cases.json", 10);
    assert_door_parity("outageView", "outage-view.cases.json", 30);
    assert_door_parity("veilYieldsToPlayer", "veil-yields-to-player.cases.json", 16);
    assert_door_parity("jellyfinHealthMachine", "jellyfin-health-machine.cases.json", 8);
}

#[test]
fn the_jellyfin_probe_matches_the_typescript_rule() {
    assert_door_parity("jellyfinProbe", "jellyfin-probe.cases.json", 20);
}
