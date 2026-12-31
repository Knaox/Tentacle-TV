// Le premier passage dans un profil, marqué fait pour le compte du banc : le
// code PIN conseillé, les bibliothèques de la barre, la photo. Les mêmes
// valeurs que nav-golden (`lib/config.mjs`), recopiées : la cabine tourne hors
// du dépôt, sans lui.
export const BENCH_RAIL_PROFILES = JSON.stringify({ "banc-user": { masquees: [], setupDone: true }, "banc-guest": { masquees: [], setupDone: true } });
export const BENCH_PIN_SETUP = JSON.stringify({ "banc-user": 1, "banc-guest": 1 });
export const BENCH_AVATAR_OFFERED = JSON.stringify(["banc-user", "banc-guest"]);
