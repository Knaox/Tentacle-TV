// La RELANCE du build en service (« Re-run failed jobs ») : vécu le 10/12/2026 — run 48649567309,
// build 1547837 : macOS annulé faute de runner, Linux a publié seul ; relancé, macOS est allé sur
// TestFlight, mais le flux a refusé « le build 1547837 ne dépasse pas celui en service ». Une relance
// COMPLÈTE le flux (même build, mêmes archives, quelque chose en plus) ; elle ne le refait jamais.
import assert from 'node:assert/strict';
import { execFileSync, spawnSync } from 'node:child_process';
import { generateKeyPairSync } from 'node:crypto';
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { DEV_FEED_ASSET, DEV_MANDATORY_REASON, TESTFLIGHT_STORE_URL, devAssetUrl, devFeedManifest } from '../lib/desktop-feed-dev.mjs';
import { openEnvelope, publicKeyOf } from '../lib/desktop-feed-sign.mjs';

const X86 = 'linux-x86_64-appimage';
const ARM = 'linux-arm64-appimage';
const BUILD = 1547837;
const archive = (arch, build = BUILD, over = {}) => ({
  url: devAssetUrl('Knaox/Tentacle-TV', `Tentacle_TV-1.51.0-b${build}-${arch}.AppImage`), sha256: 'a'.repeat(64), size: 9, ...over,
});
const linux = (build = BUILD) => ({ [X86]: archive('x86_64', build) });
const run = (over) => devFeedManifest({
  previous: null, version: '1.51.0', build: BUILD, assets: null, testflight: false, notes: { fr: 'dev', en: 'dev' }, now: 1000, ...over,
});
// Le flux du premier passage : Linux seul (TestFlight sert encore un build plus ancien, ou rien).
const linuxAlone = (over = {}) => run({ assets: linux(), ...over }).manifest;

test('relance qui ajoute TestFlight : le flux en service est complété, Linux n\'y bouge pas', () => {
  const previous = linuxAlone();
  const { problems, manifest } = run({ previous, assets: linux(), testflight: true, now: 2000 });
  assert.deepEqual(problems, []);
  assert.deepEqual([manifest.build, manifest.assets, manifest.issuedAt], [BUILD, previous.assets, 2000]);
  assert.deepEqual(manifest.stores, { testflight: { version: '1.51.0', build: BUILD, url: TESTFLIGHT_STORE_URL } });
  // TestFlight servait un build plus ancien : son entrée passe à celui-ci.
  const older = run({ testflight: true, build: BUILD - 500 }).manifest;
  const withOlder = linuxAlone({ previous: older, now: 2000 });
  assert.equal(withOlder.stores.testflight.build, BUILD - 500);
  const completed = run({ previous: withOlder, assets: linux(), testflight: true, now: 3000 });
  assert.deepEqual(completed.problems, []);
  assert.equal(completed.manifest.stores.testflight.build, BUILD);
});

test('relance obligatoire : TestFlight reçoit le même plancher que Linux', () => {
  const previous = linuxAlone({ mandatory: true });
  assert.equal(previous.minBuild, BUILD);
  const { problems, manifest } = run({ previous, assets: linux(), testflight: true, mandatory: true, now: 2000 });
  assert.deepEqual(problems, []);
  assert.deepEqual([manifest.severity, manifest.minBuild, manifest.stores.testflight.minBuild], ['critical', BUILD, BUILD]);
  assert.deepEqual(manifest.reason, DEV_MANDATORY_REASON);
});

test('relance qui ajoute l\'archive d\'une autre cible : permise, celle en service reste identique', () => {
  const previous = linuxAlone();
  const { problems, manifest } = run({ previous, assets: { ...linux(), [ARM]: archive('aarch64') }, now: 2000 });
  assert.deepEqual(problems, []);
  assert.deepEqual(Object.keys(manifest.assets), [ARM, X86]);
  assert.deepEqual(manifest.assets[X86], previous.assets[X86]);
});

test('relance identique : refusée, elle n\'ajoute rien', () => {
  const previous = linuxAlone();
  assert.match(run({ previous, assets: linux(), now: 2000 }).problems.join('\n'),
    /le build 1547837 ne dépasse pas celui en service \(1547837\) et ne lui ajoute rien/);
  // Les deux déjà publiés : TestFlight ne repart pas non plus.
  const both = run({ previous, assets: linux(), testflight: true, now: 2000 }).manifest;
  assert.match(run({ previous: both, assets: linux(), testflight: true, now: 3000 }).problems.join('\n'),
    /build TestFlight 1547837 ne dépasse pas celui en service \(1547837\)/);
});

test('build plus petit : refusé, même s\'il ajoute TestFlight', () => {
  const previous = linuxAlone();
  const smaller = run({ previous, build: BUILD - 1, assets: linux(BUILD - 1), testflight: true, now: 2000 });
  assert.equal(smaller.manifest, null);
  assert.match(smaller.problems.join('\n'), /le build 1547836 ne dépasse pas celui en service \(1547837\) : aucune app ne le prendrait/);
});

test('même build qui change ou retire une archive déjà publiée : refusé, même avec TestFlight en plus', () => {
  const previous = linuxAlone();
  const changed = (over) => run({ previous, assets: { [X86]: archive('x86_64', BUILD, over) }, testflight: true, now: 2000 });
  for (const over of [{ sha256: 'b'.repeat(64) }, { size: 10 }, { url: devAssetUrl('Knaox/Tentacle-TV', 'autre.AppImage') }]) {
    const { problems, manifest } = changed(over);
    assert.equal(manifest, null, JSON.stringify(over));
    assert.match(problems.join('\n'), /build 1547837 est déjà en service avec une autre archive « linux-x86_64-appimage » .* ne la change pas/);
  }
  const two = run({ previous, assets: { ...linux(), [ARM]: archive('aarch64') }, now: 2000 }).manifest;
  assert.match(run({ previous: two, assets: linux(), testflight: true, now: 3000 }).problems.join('\n'),
    /avec l'archive « linux-arm64-appimage » : une relance ne la retire pas/);
});

test('même build sous une autre version ou à un autre niveau : refusé', () => {
  const previous = linuxAlone();
  assert.match(run({ previous, version: '1.52.0', assets: { [X86]: archive('x86_64') }, testflight: true, now: 2000 }).problems.join('\n'),
    /déjà en service en 1\.51\.0 : une relance ne le livre pas en 1\.52\.0/);
  assert.match(run({ previous, assets: linux(), testflight: true, mandatory: true, now: 2000 }).problems.join('\n'),
    /au niveau normal : une relance ne le passe pas en mandatory/);
});

test('le script : Linux seul, puis la relance qui ajoute TestFlight — la relecture vise le build d\'avant', () => {
  const script = fileURLToPath(new URL('../desktop-feed-dev.mjs', import.meta.url));
  const dir = mkdtempSync(join(tmpdir(), 'feed-rerun-'));
  const key = generateKeyPairSync('ed25519').privateKey.export({ type: 'pkcs8', format: 'pem' });
  const env = { ...process.env, SIGNING_KEY: key, PUBLIC_KEYS: `t:${publicKeyOf(key)}`, GITHUB_REPOSITORY: 'Knaox/Tentacle-TV' };
  writeFileSync(join(dir, 'app.AppImage'), 'ELF de banc');
  writeFileSync(join(dir, 'build-info.json'), JSON.stringify({ schema: 1, jellyfinDirect: true, build: 100, updateChannel: 'dev' }));
  const decide = (out, more = []) => spawnSync(process.execPath, [script, 'decide', '--appimage', join(dir, 'app.AppImage'),
    '--build-info', join(dir, 'build-info.json'), '--version', '1.51.0', '--build', '100', '--sha', 'abc', '--out', join(dir, out), ...more],
  { env, encoding: 'utf8' });
  const first = decide('first');
  assert.equal(first.status, 0, first.stdout + first.stderr);
  const feed = join(dir, 'first', DEV_FEED_ASSET);
  // (issuedAt est en secondes : la relance n'arrive jamais dans la même seconde.)
  execFileSync(process.execPath, ['-e', 'setTimeout(() => {}, 1100)']);
  const again = decide('again', ['--previous', feed, '--testflight']);
  assert.equal(again.status, 0, again.stdout + again.stderr);
  assert.match(again.stdout, /relancé : le flux est complété/);
  const opened = openEnvelope(readFileSync(join(dir, 'again', DEV_FEED_ASSET), 'utf8'), { t: publicKeyOf(key) });
  assert.deepEqual([opened.manifest.build, opened.manifest.stores.testflight.build], [100, 100]);
  // La règle de l'app se joue pour un appareil au build D'AVANT : 99, pas le build relancé.
  const plan = JSON.parse(readFileSync(join(dir, 'again', 'plan.json'), 'utf8'));
  assert.deepEqual([plan.asset, plan.previousBuild, plan.testflight], ['Tentacle_TV-1.51.0-b100-x86_64.AppImage', 99, { previousVersion: '1.51.0', previousBuild: 99 }]);
  // Relance identique, ou archive reconstruite (autres octets) : rien ne part.
  assert.match(decide('same', ['--previous', feed]).stdout, /::error::canal dev : le build 100 ne dépasse pas celui en service \(100\) et ne lui ajoute rien/);
  writeFileSync(join(dir, 'app.AppImage'), 'ELF reconstruit');
  assert.match(decide('rebuilt', ['--previous', feed, '--testflight']).stdout, /::error::.*une autre archive « linux-x86_64-appimage »/);
});
