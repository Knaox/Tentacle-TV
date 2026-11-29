// La portée du contrôle Rust d'un changement (`lib/rust-scope.mjs`).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { checkArgument, rustScope } from '../lib/rust-scope.mjs';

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
