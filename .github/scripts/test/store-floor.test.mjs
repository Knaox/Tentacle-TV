// L'obligatoire d'une livraison du bureau (06/12, axe `win-maj`) : au cran dev par le flux signé, au
// cran store pour Windows par le PLANCHER du bloc `microsoftStore` de updates/store-versions.json —
// posé dès la soumission, jamais baissé, lu par le moteur (`app_update/store_listing.rs`).
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { WINDOWS_BLOCK, mandatoryScope, raiseFloor } from '../lib/store-floor.mjs';

const CLI = fileURLToPath(new URL('../store-floor.mjs', import.meta.url));
const run = (...args) => spawnSync(process.execPath, [CLI, ...args], { encoding: 'utf8' });

test('au cran dev, le flux signé dit l’obligatoire : aucun plancher de boutique', () => {
  assert.deepEqual(mandatoryScope({ channel: 'dev', targets: 'linux' }), { refusal: null, floor: false, warning: null });
});

test('au cran store, Windows reçoit le plancher ; les autres cibles partent en normale, et le run le dit', () => {
  assert.deepEqual(mandatoryScope({ channel: 'store', targets: 'windows' }), { refusal: null, floor: true, warning: null });
  const all = mandatoryScope({ channel: 'store', targets: 'all' });
  assert.equal(all.floor, true);
  assert.match(all.warning, /seul Windows .* macos, linux part en mise à jour normale/);
  const two = mandatoryScope({ channel: 'store', targets: 'macos,windows' });
  assert.deepEqual([two.floor, two.refusal], [true, null]);
  assert.match(two.warning, /macos part/);
});

test('sans Windows au cran store, ou aux crans build et test, le run s’arrête avant le bump', () => {
  assert.match(mandatoryScope({ channel: 'store', targets: 'macos,linux' }).refusal, /ne vaut que pour Windows/);
  for (const channel of ['build', 'test', '']) {
    const scope = mandatoryScope({ channel, targets: 'windows' });
    assert.match(scope.refusal, /rien n'est publié/, channel);
    assert.equal(scope.floor, false);
  }
});

const listing = (minVersion) => ({
  $comment: '…',
  macAppStore: { version: '1.50.0', appId: '6760205634' },
  [WINDOWS_BLOCK]: { version: '1.50.0', notes: { fr: '• a', en: '• a' }, ...(minVersion ? { minVersion } : {}) },
});

test('le plancher se pose dans le bloc Windows, le reste du fichier intact', () => {
  const { manifest, before, after, changed } = raiseFloor(listing(), '1.51.0');
  assert.deepEqual([before, after, changed], [null, '1.51.0', true]);
  assert.deepEqual(manifest[WINDOWS_BLOCK], { ...listing()[WINDOWS_BLOCK], minVersion: '1.51.0' });
  assert.deepEqual(manifest.macAppStore, listing().macAppStore);
  assert.equal(manifest.$comment, '…');
});

test('jamais baissé : un plancher plus haut reste, un illisible est remplacé', () => {
  assert.deepEqual(
    (({ before, after, changed }) => [before, after, changed])(raiseFloor(listing('1.52.0'), '1.51.0')),
    ['1.52.0', '1.52.0', false],
  );
  assert.equal(raiseFloor(listing('1.51.0'), '1.51.0').changed, false);
  assert.equal(raiseFloor(listing('1.51.0'), '1.53.0').after, '1.53.0');
  assert.equal(raiseFloor(listing('x'), '1.51.0').after, '1.51.0');
});

test('une version illisible ou un fichier sans bloc Windows : refus nommé', () => {
  assert.throws(() => raiseFloor(listing(), '1.51'), /version illisible/);
  assert.throws(() => raiseFloor({ macAppStore: {} }, '1.51.0'), /bloc microsoftStore absent/);
});

test('la commande : garde avant le bump, puis pose dans le fichier', () => {
  const ok = run('guard', '--channel', 'store', '--targets', 'all');
  assert.equal(ok.status, 0);
  assert.equal(ok.stdout.trim(), 'floor=true');
  assert.match(ok.stderr, /::warning::/);
  const refused = run('guard', '--channel', 'test', '--targets', 'windows');
  assert.equal(refused.status, 1);
  assert.match(refused.stderr, /::error::/);

  const file = join(mkdtempSync(join(tmpdir(), 'store-floor-')), 'store-versions.json');
  writeFileSync(file, `${JSON.stringify(listing(), null, 2)}\n`);
  const raised = run('raise', '--version', '1.51.0', '--file', file);
  assert.equal(raised.status, 0, raised.stderr);
  assert.match(raised.stdout, /\(aucun\) → 1\.51\.0/);
  assert.equal(JSON.parse(readFileSync(file, 'utf8'))[WINDOWS_BLOCK].minVersion, '1.51.0');
  assert.equal(run('raise', '--version', 'x', '--file', file).status, 1);
});
