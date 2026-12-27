// La portée du contrôle Rust d'un changement (`lib/rust-scope.mjs`).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { checkArgument, checkMatrix, rustScope } from '../lib/rust-scope.mjs';

test('un changement du web, du mobile ou de la doc ne réveille pas le Rust', () => {
  assert.equal(rustScope(['apps/web/src/App.tsx', 'apps/mobile/app.json', 'CLAUDE.md']), 'none');
  assert.equal(rustScope(['apps/desktop/packaging/README.md', 'core/README.md']), 'none');
  assert.equal(rustScope(['apps/desktop/packaging/icons/icon.png', 'apps/desktop/packaging/windows/mpv/libmpv-2.dll']), 'none');
});

test('le bureau seul ne rejoue que le bureau ; le moteur rejoue tout', () => {
  assert.equal(rustScope(['apps/desktop/crates/tentacle-gpui-kit/src/lib.rs']), 'desktop');
  assert.equal(rustScope(['apps/desktop/run.sh', 'apps/desktop/packaging/check.sh']), 'desktop');
  assert.equal(rustScope(['apps/desktop/crates/x.rs', 'core/crates/tentacle-core/src/lib.rs']), 'all');
  for (const p of ['apps/desktop/crates/tentacle-client/src/lib.rs', 'apps/desktop/crates/tentacle-updater/src/lib.rs', 'Cargo.lock', 'rust-toolchain.toml', '.cargo/config.toml']) {
    assert.equal(rustScope([p]), 'all', p);
  }
});

test('la portée donne l’argument de check.sh', () => {
  assert.equal(checkArgument('none'), null);
  assert.equal(checkArgument('desktop'), '--desktop');
  assert.equal(checkArgument('all'), 'all');
});

// Le contrôle entier vit à deux endroits : `check.sh` (le poste, le crochet) et la matrice de la CI. Un morceau ajouté à l'un
// et pas à l'autre ne se jouerait plus sur GitHub, en silence.
test('la matrice de la CI joue exactement les morceaux de check.sh, chacun une fois', () => {
  const sh = readFileSync(new URL('../../../apps/desktop/packaging/check.sh', import.meta.url), 'utf8');
  const local = (scope) => sh.match(new RegExp(`^  ${scope}\\) parts="([^"]+)"`, 'm'))[1].split(' ');
  const played = (scope) => checkMatrix(scope).flatMap((row) => row.parts.split(' '));
  assert.deepEqual(played('none'), []);
  assert.deepEqual(played('desktop'), local('--desktop'));
  assert.deepEqual(played('all').filter((part) => part !== 'updater'), local('all'));
  assert.deepEqual([...local('--core'), ...local('--desktop')], local('all'));
  // La mise à jour a du code propre à macOS : le moteur jugé sous Linux ne la dispense pas du Mac.
  const updater = checkMatrix('all').find((row) => row.parts.includes('updater'));
  assert.match(updater.runner, /^macos-/);
  for (const part of played('all')) assert.match(sh, new RegExp(`^if plays ${part}; then$`, 'm'), part);
});

test('un cache par morceau : deux machines qui écrivent la même clé se la disputeraient', () => {
  const caches = checkMatrix('all').map((row) => row.cache);
  assert.equal(new Set(caches).size, caches.length);
});
