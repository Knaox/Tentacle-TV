// Le build OBLIGATOIRE du cran dev (L-15, vague 4L) : la livraison signe un PLANCHER DES BUILDS
// (`minBuild`) — à la racine pour l'archive de Linux, dans l'entrée TestFlight pour macOS —, chaque
// livraison normale le REPORTE, et la relecture attend alors l'écran plein, pas un avis.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { generateKeyPairSync } from 'node:crypto';
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { deliveryManifest, reviewProblems } from '../lib/desktop-feed.mjs';
import { DEV_MANDATORY_REASON, devAssetUrl, devFeedManifest } from '../lib/desktop-feed-dev.mjs';
import { openEnvelope, publicKeyOf } from '../lib/desktop-feed-sign.mjs';

const KEY = 'linux-x86_64-appimage';
const linux = (build) => ({ [KEY]: { url: devAssetUrl('Knaox/Tentacle-TV', `Tentacle_TV-1.50.0-b${build}-x86_64.AppImage`), sha256: 'a'.repeat(64), size: 9 } });
const run = (over) => devFeedManifest({ previous: null, version: '1.50.0', build: 100, assets: null, testflight: false, notes: { fr: 'dev', en: 'dev' }, now: 1000, ...over });

test('macOS + Linux, obligatoire : les deux planchers à CE build, la raison dans les deux langues', () => {
  const { problems, manifest } = run({ assets: linux(100), testflight: true, mandatory: true });
  assert.deepEqual(problems, []);
  assert.deepEqual([manifest.severity, manifest.minBuild, manifest.stores.testflight.minBuild], ['critical', 100, 100]);
  assert.deepEqual(manifest.reason, DEV_MANDATORY_REASON);
  assert.ok(DEV_MANDATORY_REASON.fr && DEV_MANDATORY_REASON.en);
});

test('les livraisons normales suivantes REPORTENT les planchers — sans jamais les baisser', () => {
  const mandatory = run({ assets: linux(100), testflight: true, mandatory: true }).manifest;
  const both = run({ previous: mandatory, assets: linux(101), build: 101, testflight: true, now: 2000 }).manifest;
  assert.deepEqual([both.severity, both.minBuild, both.stores.testflight.minBuild], ['minor', 100, 100]);
  // La raison suit le plancher : l'écran plein d'un appareil resté derrière dit toujours pourquoi.
  assert.deepEqual(both.reason, DEV_MANDATORY_REASON);
  const macOnly = run({ previous: both, build: 102, testflight: true, now: 3000 }).manifest;
  assert.deepEqual([macOnly.minBuild, macOnly.stores.testflight.minBuild, macOnly.stores.testflight.build], [100, 100, 102]);
  const linuxOnly = run({ previous: macOnly, assets: linux(103), build: 103, now: 4000 }).manifest;
  assert.deepEqual([linuxOnly.minBuild, linuxOnly.stores.testflight], [100, macOnly.stores.testflight]);
});

test('chaque plancher suit ce que le run livre : Linux seul obligatoire ne touche pas TestFlight', () => {
  const served = run({ testflight: true }).manifest;
  assert.equal('minBuild' in served.stores.testflight, false);
  assert.equal('reason' in served, false, 'aucun plancher : aucune raison');
  const linuxOnly = run({ previous: served, assets: linux(101), build: 101, mandatory: true, now: 2000 }).manifest;
  assert.deepEqual([linuxOnly.minBuild, 'minBuild' in linuxOnly.stores.testflight], [101, false]);
  // macOS seul obligatoire : seule l'entrée TestFlight prend un plancher ; l'archive garde le sien.
  const macOnly = run({ previous: linuxOnly, build: 102, testflight: true, mandatory: true, now: 3000 }).manifest;
  assert.deepEqual([macOnly.minBuild, macOnly.stores.testflight.minBuild, macOnly.severity], [101, 102, 'critical']);
});

test('refusés : un plancher mal formé ou au-dessus de ce qui est servi', () => {
  const base = { version: '1.50.0', build: 101, channel: 'dev', level: 'normal', targets: [KEY], assets: linux(101), notes: { fr: 'd', en: 'd' }, now: 2000 };
  const previous = { version: '1.50.0', build: 100, channel: 'dev', severity: 'minor', issuedAt: 1000, minBuild: 'cent', assets: linux(100) };
  assert.match(deliveryManifest({ ...base, previous }).problems.join('\n'), /plancher des builds en service « cent » mal formé/);
  const stores = { testflight: { version: '1.50.0', build: 100, minBuild: 101, url: 'https://beta.itunes.apple.com/v1/app/1' } };
  assert.match(deliveryManifest({ ...base, previous: null, stores }).problems.join('\n'), /au-dessus du build servi \(100\)/);
});

test('avant publication : l\'app doit relire les MÊMES planchers', () => {
  const decided = run({ assets: linux(100), testflight: true, mandatory: true }).manifest;
  const read = { ...decided, level: 'mandatory', stores: { testflight: { ...decided.stores.testflight } } };
  const downloads = { [KEY]: { sha256: 'a'.repeat(64), size: 9 } };
  assert.deepEqual(reviewProblems({ decided, readBack: { ok: true, manifest: read }, downloads }), []);
  // Une app d'avant L-15 relirait le flux sans plancher : la relecture du run, elle, l'exige.
  assert.match(reviewProblems({ decided, readBack: { ok: true, manifest: { ...read, minBuild: 0 } }, downloads }).join('\n'), /plancher des builds : l'app lit « 0 », la décision était « 100 »/);
  const lost = { ...read, stores: { testflight: { ...read.stores.testflight, minBuild: 0 } } };
  assert.match(reviewProblems({ decided, readBack: { ok: true, manifest: lost }, downloads }).join('\n'), /boutique « testflight » : l'app ne lit pas/);
});

test('le script : --mandatory décide, signe, et la relecture attend l\'écran plein', () => {
  const script = fileURLToPath(new URL('../desktop-feed-dev.mjs', import.meta.url));
  const dir = mkdtempSync(join(tmpdir(), 'feed-mandatory-'));
  const key = generateKeyPairSync('ed25519').privateKey.export({ type: 'pkcs8', format: 'pem' });
  const env = { ...process.env, SIGNING_KEY: key, PUBLIC_KEYS: `t:${publicKeyOf(key)}`, GITHUB_REPOSITORY: 'Knaox/Tentacle-TV' };
  const node = (args) => spawnSync(process.execPath, [script, ...args], { env, encoding: 'utf8' });
  writeFileSync(join(dir, 'app.AppImage'), 'ELF de banc');
  writeFileSync(join(dir, 'info.json'), JSON.stringify({ schema: 1, jellyfinDirect: true, build: 100, updateChannel: 'dev' }));
  const decided = node(['decide', '--version', '1.50.0', '--build', '100', '--sha', 'abc', '--testflight', '--mandatory',
    '--appimage', join(dir, 'app.AppImage'), '--build-info', join(dir, 'info.json'), '--out', join(dir, 'out')]);
  assert.equal(decided.status, 0, decided.stdout + decided.stderr);
  assert.match(decided.stdout, /build 100, OBLIGATOIRE/);
  const opened = openEnvelope(readFileSync(join(dir, 'out', 'dev.json'), 'utf8'), { t: publicKeyOf(key) });
  assert.deepEqual([opened.manifest.minBuild, opened.manifest.stores.testflight.minBuild], [100, 100]);
  const plan = JSON.parse(readFileSync(join(dir, 'out', 'plan.json'), 'utf8'));
  assert.equal(plan.mandatory, true);
  const manifest = { ...opened.manifest, level: 'mandatory' };
  const review = (linuxVerdict, macVerdict) => {
    writeFileSync(join(dir, 'l.json'), JSON.stringify({ ok: true, manifest, verdict: linuxVerdict }));
    writeFileSync(join(dir, 'm.json'), JSON.stringify({ ok: true, manifest, verdict: macVerdict }));
    return node(['review', '--decided', join(dir, 'out', 'decided.json'), '--plan', join(dir, 'out', 'plan.json'),
      '--read-back', join(dir, 'l.json'), '--read-back-testflight', join(dir, 'm.json'), '--downloaded', join(dir, 'out', plan.asset)]);
  };
  const block = (action) => ({ prompt: 'block', release: '1.50.0+100', action, stableExit: action === 'openStore' });
  assert.equal(review(block('install'), block('openStore')).status, 0);
  // Un simple avis (la règle d'avant L-15) ne suffit pas à un build obligatoire.
  const propose = { prompt: 'propose', release: '1.50.0+100', action: 'install' };
  assert.match(review(propose, block('openStore')).stdout, /Linux : .* « block » pour « 1\.50\.0\+100 » était attendu/);
  assert.match(review(block('install'), block('install')).stdout, /TestFlight : une app au build d'avant ne prendrait pas/);
});
