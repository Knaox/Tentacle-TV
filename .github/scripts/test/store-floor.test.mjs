// L'obligatoire d'une livraison du bureau (06/12, axe `win-maj` ; Mac et Linux : 25/12) : au cran dev par le
// flux signé, au cran store par un PLANCHER — celui du bloc de chaque boutique dans
// updates/store-versions.json, posé dès la soumission, jamais baissé, lu par le moteur
// (`app_update/store_listing.rs`) ; celui du flux stable pour Linux (desktop-feed-release.test.mjs).
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { MAC_BLOCK, WINDOWS_BLOCK, mandatoryScope, raiseFloor } from '../lib/store-floor.mjs';

const CLI = fileURLToPath(new URL('../store-floor.mjs', import.meta.url));
const run = (...args) => spawnSync(process.execPath, [CLI, ...args], { encoding: 'utf8' });

const none = { windows: false, macos: false, linux: false };

test('au cran dev, le flux signé dit l’obligatoire : aucun plancher de boutique', () => {
  assert.deepEqual(mandatoryScope({ channel: 'dev', targets: 'linux' }), { refusal: null, ...none });
});

test('au cran store, chaque système livré reçoit son plancher, et lui seul', () => {
  assert.deepEqual(mandatoryScope({ channel: 'store', targets: 'windows' }), { refusal: null, ...none, windows: true });
  assert.deepEqual(mandatoryScope({ channel: 'store', targets: 'macos, linux' }), { refusal: null, ...none, macos: true, linux: true });
  assert.deepEqual(mandatoryScope({ channel: 'store', targets: 'all' }), { refusal: null, windows: true, macos: true, linux: true });
});

test('aux crans build et test, le run s’arrête avant le bump', () => {
  for (const channel of ['build', 'test', '']) {
    const { refusal, ...floors } = mandatoryScope({ channel, targets: 'all' });
    assert.match(refusal, /rien n'est publié/, channel);
    assert.deepEqual(floors, none);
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

test('le Mac App Store a le sien, sans toucher à celui de Windows', () => {
  const { manifest, after } = raiseFloor(listing('1.50.0'), '1.51.0', MAC_BLOCK);
  assert.equal(after, '1.51.0');
  assert.deepEqual(manifest[MAC_BLOCK], { ...listing()[MAC_BLOCK], minVersion: '1.51.0' });
  assert.deepEqual(manifest[WINDOWS_BLOCK], listing('1.50.0')[WINDOWS_BLOCK]);
  assert.throws(() => raiseFloor({ linux: {} }, '1.51.0', 'linux'), /pas le bloc d'une boutique/);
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
  assert.deepEqual(ok.stdout.trim().split('\n'), ['windows=true', 'macos=true', 'linux=true']);
  assert.equal(ok.stderr, '');
  const refused = run('guard', '--channel', 'test', '--targets', 'windows');
  assert.equal(refused.status, 1);
  assert.match(refused.stderr, /::error::/);

  const file = join(mkdtempSync(join(tmpdir(), 'store-floor-')), 'store-versions.json');
  writeFileSync(file, `${JSON.stringify(listing(), null, 2)}\n`);
  const raised = run('raise', '--version', '1.51.0', '--file', file);
  assert.equal(raised.status, 0, raised.stderr);
  assert.match(raised.stdout, /\(aucun\) → 1\.51\.0/);
  assert.equal(JSON.parse(readFileSync(file, 'utf8'))[WINDOWS_BLOCK].minVersion, '1.51.0');
  const mac = run('raise', '--version', '1.51.0', '--block', MAC_BLOCK, '--file', file);
  assert.match(mac.stdout, /macAppStore\.minVersion : \(aucun\) → 1\.51\.0/);
  assert.equal(JSON.parse(readFileSync(file, 'utf8'))[MAC_BLOCK].minVersion, '1.51.0');
  assert.equal(run('raise', '--version', 'x', '--file', file).status, 1);
});
