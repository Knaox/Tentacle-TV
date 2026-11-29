// Essais de la correspondance des places clone → dépôt officiel (`official-sync-paths.mjs`).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { placeOf, rewritable, rewriteText, shiftOf } from './official-sync-paths.mjs';

test('les places : le bureau et ses deux crates de ui/ dans apps/desktop, le reste chez lui', () => {
  assert.equal(placeOf('desktop/run.sh'), 'apps/desktop/run.sh');
  assert.equal(placeOf('desktop'), 'apps/desktop');
  assert.equal(placeOf('ui/crates/tentacle-client/src/lib.rs'), 'apps/desktop/crates/tentacle-client/src/lib.rs');
  assert.equal(placeOf('ui/crates/tentacle-updater'), 'apps/desktop/crates/tentacle-updater');
  assert.equal(placeOf('ui/crates/tentacle-shell/src/i18n/generated/fr.json'), 'apps/desktop/crates/tentacle-gpui-kit/src/i18n/generated/fr.json');
  for (const same of ['core/crates/tentacle-core/src/lib.rs', 'rust-toolchain.toml', '.cargo/config.toml', 'desktop-x/a', 'ui/crates/tentacle-shell/src/lib.rs']) {
    assert.equal(placeOf(same), same);
  }
  assert.equal(shiftOf('desktop/packaging/check.sh'), 1);
  assert.equal(shiftOf('ui/crates/tentacle-client/tests/door_parity.rs'), 1);
  assert.equal(shiftOf('core/tools/check.sh'), 0);
});

test('les textes réécrits : jamais les copies à l’octet, ni les images, ni la synchro elle-même', () => {
  assert.ok(rewritable('desktop/run.sh') && rewritable('desktop/crates/x/build.rs') && rewritable('desktop/Cargo.toml'));
  assert.ok(rewritable('core/tools/check.sh') && rewritable('desktop/crates/x/src/help/licenses.tsv'));
  for (const kept of ['desktop/vendor/gpui-pre-apple/src/lib.rs', 'desktop/recette/ref/run.mjs', 'desktop/packaging/official-sync.mjs',
    'desktop/packaging/official-sync-paths.test.mjs', 'desktop/crates/x/assets/icons/a.svg', 'desktop/packaging/icons/icon.png',
    'ui/crates/tentacle-shell/src/i18n/generated/fr.json', 'desktop/packaging/deps/mpv-patches/0001-x.patch']) {
    assert.ok(!rewritable(kept), kept);
  }
});

test('un chemin relatif qui sort vers la racine gagne le niveau du déplacement', () => {
  const build = 'let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../versions.json");';
  assert.equal(rewriteText('desktop/crates/tentacle-gpui-shell/build.rs', build), build.replace('/../../../', '/../../../../'));
  const parity = '.join("../../../core/parity")';
  assert.equal(rewriteText('ui/crates/tentacle-client/tests/door_parity.rs', parity), '.join("../../../../core/parity")');
  const web = '"/../../../apps/web/public/avatars/",';
  assert.equal(rewriteText('desktop/crates/tentacle-gpui-accounts/src/avatars/assets.rs', web), '"/../../../../apps/web/public/avatars/",');
  // Sans sortir de son arbre, rien ne bouge : le bureau part en entier.
  const icon = 'include_bytes!("../../../packaging/icons/icon.icns")';
  assert.equal(rewriteText('desktop/crates/tentacle-gpui-shell/src/platform.rs', icon), icon);
  // Un fichier qui garde sa place garde ses chemins.
  const locales = 'concat!(env!("CARGO_MANIFEST_DIR"), "/../../../packages/shared/src/i18n/locales")';
  assert.equal(rewriteText('core/crates/tentacle-core/src/accounts/pair_entry.rs', locales), locales);
});

test('include_str! et path = « … » : le plus court chemin vers la nouvelle place', () => {
  const manifest = [
    'tentacle-core = { path = "../core/crates/tentacle-core" }',
    'tentacle-client = { path = "../ui/crates/tentacle-client" }',
    'tentacle-updater = { path = "../ui/crates/tentacle-updater" }',
  ].join('\n');
  assert.equal(rewriteText('desktop/Cargo.toml', `${manifest}\nexclude = ["vendor"]\n`).split('\n').slice(0, 3).join('\n'), [
    'tentacle-core = { path = "../../core/crates/tentacle-core" }',
    'tentacle-client = { path = "crates/tentacle-client" }',
    'tentacle-updater = { path = "crates/tentacle-updater" }',
  ].join('\n'));
  const catalog = 'Lang::Fr => include_str!("../../../../../ui/crates/tentacle-shell/src/i18n/generated/fr.json"),';
  assert.equal(rewriteText('desktop/crates/tentacle-gpui-kit/src/i18n/catalog.rs', catalog), 'Lang::Fr => include_str!("generated/fr.json"),');
});

test('les montées jusqu’à la racine gagnent le niveau ; celles qui restent dans le bureau, non', () => {
  assert.equal(rewriteText('desktop/packaging/check.sh', 'root="$(cd "$(dirname "$0")/../.." && pwd)"\n  cd desktop\n'),
    'root="$(cd "$(dirname "$0")/../../.." && pwd)"\n  cd apps/desktop\n');
  assert.equal(rewriteText('desktop/packaging/macos/package.sh', 'root="$(cd "$here/../../.." && pwd)"'), 'root="$(cd "$here/../../../.." && pwd)"');
  assert.equal(rewriteText('desktop/recette/gpui/tour2.sh', 'cd "$(dirname "$0")/../../.."'), 'cd "$(dirname "$0")/../../../.."');
  for (const kept of ['bash "$here/../cross/licenses.sh"', 'cef_scripts="$(cd "$here/../../deps" && pwd)"', 'dll="$here/../packaging/windows/mpv/libmpv-2.dll"']) {
    assert.equal(rewriteText('desktop/packaging/macos/deps/mac-x86_64.sh', kept), kept);
  }
  const traces = 'const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");\nconst x = ["core", "desktop"];\n' +
    'const SKIPPED_DIRS = ["core/parity/", "desktop/recette/ref/"];\n';
  const tracesOut = rewriteText('desktop/tools/extension-traces-check.mjs', traces);
  assert.ok(tracesOut.startsWith('const root = resolve(dirname(fileURLToPath(import.meta.url)), "../../..");\nconst x = ["core", "apps/desktop"];\n'));
  assert.match(tracesOut, /"apps\/desktop\/recette\/ref\/",\n  \/\/ .*\n  "apps\/desktop\/crates\/tentacle-gpui-kit\/src\/i18n\/generated\/"\];\n$/);
  assert.equal(rewriteText('desktop/tools/gen-theme.py', 'ROOT = Path(__file__).resolve().parents[2]'), 'ROOT = Path(__file__).resolve().parents[3]');
  const own = 'GENERATED = Path(__file__).resolve().parents[1] / "crates/x"';
  assert.equal(rewriteText('desktop/tools/theme-contrast.py', own), own);
});

test('les mentions depuis la racine suivent — jamais un nom qui contient « desktop »', () => {
  const lines = [
    'step "zones"; node desktop/tools/gpui-deps-check.mjs',
    'cp "$root/desktop/crates/tentacle-gpui-kit/assets/icons/LICENSE-phosphor.txt" "$out/Phosphor.txt"',
    'cargo tree --manifest-path desktop/Cargo.toml -p tentacle-gpui',
    '//! la mise à jour (`ui/crates/tentacle-updater/src/envelope.rs`)',
    'target="${CARGO_TARGET_DIR:-$HOME/.cache/tentacle-desktop/target}"',
    'le flux (`updates/desktop/latest.json`), la coquille (`apps/desktop-cef/`)',
    'assert!(all.iter().any(|c| c.note.contains("desktop/vendor/")));',
  ].join('\n');
  assert.equal(rewriteText('desktop/packaging/macos/licenses.sh', lines), [
    'step "zones"; node apps/desktop/tools/gpui-deps-check.mjs',
    'cp "$root/apps/desktop/crates/tentacle-gpui-kit/assets/icons/LICENSE-phosphor.txt" "$out/Phosphor.txt"',
    'cargo tree --manifest-path apps/desktop/Cargo.toml -p tentacle-gpui',
    '//! la mise à jour (`apps/desktop/crates/tentacle-updater/src/envelope.rs`)',
    'target="${CARGO_TARGET_DIR:-$HOME/.cache/tentacle-desktop/target}"',
    'le flux (`updates/desktop/latest.json`), la coquille (`apps/desktop-cef/`)',
    'assert!(all.iter().any(|c| c.note.contains("apps/desktop/vendor/")));',
  ].join('\n'));
  // Dans le Rust, les commentaires suivent, jamais une chaîne (rustfmt, 120 colonnes).
  const rust = '//! lancé par `desktop/run.sh`\nlet crates = path.parent().expect("desktop/crates");\n';
  assert.equal(rewriteText('desktop/crates/tentacle-gpui-kit/src/wheel.rs', rust),
    '//! lancé par `apps/desktop/run.sh`\nlet crates = path.parent().expect("desktop/crates");\n');
  // Le moteur garde sa place, mais ses mentions du bureau suivent.
  assert.equal(rewriteText('core/tools/check.sh', 'node desktop/tools/extension-traces-check.mjs'), 'node apps/desktop/tools/extension-traces-check.mjs');
  // Un fichier du web qui n'est pas dans le bureau (relatif à son dossier) ne bouge pas.
  const web = '//! (`apps/web/src/theme/`, `desktop/windowGlassSidebar.css`) : verre ALLUMÉ';
  assert.equal(rewriteText('desktop/crates/tentacle-gpui-kit/src/glass/sidebar.rs', web), web);
  assert.equal(rewriteText('desktop/packaging/check.sh', 'espace `desktop/`)\n  cd desktop\n'), 'espace `apps/desktop/`)\n  cd apps/desktop\n');
  // Une valeur qui traverse (« desktop », sans barre) ne bouge jamais.
  const wire = 'pub const FAMILY_LAUNCH_PLATFORMS: [&str; 2] = ["desktop", "tv"];';
  assert.equal(rewriteText('core/crates/tentacle-core/src/family/picker.rs', wire), wire);
});

test('une réécriture nommée qui ne s’applique plus arrête la synchronisation', () => {
  assert.throws(() => rewriteText('desktop/packaging/check.sh', 'cd "$root/desktop"\n'), /ne s'applique plus/);
  const hits = new Set();
  rewriteText('desktop/Cargo.toml', 'members = ["crates/*"]\nexclude = ["vendor"]\n', hits);
  assert.ok(hits.has('desktop/Cargo.toml'));
  assert.match(rewriteText('desktop/Cargo.toml', '\nexclude = ["vendor"]\n'), /^exclude = \["vendor", "crates\/tentacle-client", "crates\/tentacle-updater"\]$/m);
});
