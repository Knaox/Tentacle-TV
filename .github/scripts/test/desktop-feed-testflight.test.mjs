// Le cran DEV, macOS (K-13, K-15) : le build TestFlight entre au flux dev (`stores.testflight`, avec
// SON build) seulement une fois traité et distribué ; un run d'un seul système ne touche pas l'entrée
// de l'autre ; et rien qui ne monte ne part.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { generateKeyPairSync } from 'node:crypto';
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { reviewProblems } from '../lib/desktop-feed.mjs';
import { TESTFLIGHT_STORE, TESTFLIGHT_STORE_URL, devAssetUrl, devFeedManifest } from '../lib/desktop-feed-dev.mjs';
import { openEnvelope, publicKeyOf } from '../lib/desktop-feed-sign.mjs';

const KEY = 'linux-x86_64-appimage';
const linux = (build) => ({ [KEY]: { url: devAssetUrl('Knaox/Tentacle-TV', `Tentacle_TV-1.50.0-b${build}-x86_64.AppImage`), sha256: 'a'.repeat(64), size: 9 } });
const run = (over) => devFeedManifest({ previous: null, version: '1.50.0', build: 100, assets: null, testflight: false, notes: { fr: 'dev', en: 'dev' }, now: 1000, ...over });

test('macOS seul : le build TestFlight entre au flux, rien d\'autre ne bouge', () => {
  const first = run({ testflight: true });
  assert.deepEqual(first.problems, []);
  assert.deepEqual(first.manifest.stores, { testflight: { version: '1.50.0', build: 100, url: TESTFLIGHT_STORE_URL } });
  assert.deepEqual([first.manifest.assets, first.manifest.channel, first.manifest.severity, 'build' in first.manifest], [{}, 'dev', 'minor', false]);
  // Un flux qui sert déjà Linux : son archive et son build restent les siens.
  const withLinux = run({ assets: linux(90), build: 90 }).manifest;
  const next = run({ previous: withLinux, build: 101, testflight: true, now: 2000 });
  assert.deepEqual(next.problems, []);
  assert.deepEqual([next.manifest.build, next.manifest.assets, next.manifest.issuedAt], [90, withLinux.assets, 2000]);
  assert.equal(next.manifest.stores.testflight.build, 101);
});

test('Linux seul : l\'entrée TestFlight en service est gardée ; les deux ensemble : les deux au même build', () => {
  const served = run({ testflight: true, build: 100 }).manifest;
  const later = run({ previous: served, assets: linux(101), build: 101, now: 2000 });
  assert.deepEqual(later.problems, []);
  assert.equal(later.manifest.build, 101);
  assert.equal(later.manifest.stores.testflight.build, 100, 'TestFlight sert encore le build 100');
  const both = run({ previous: later.manifest, assets: linux(102), build: 102, testflight: true, now: 3000 });
  assert.deepEqual(both.problems, []);
  assert.deepEqual([both.manifest.build, both.manifest.stores.testflight.build], [102, 102]);
});

test('refusés : rien à publier, un build TestFlight qui ne monte pas, un flux qui recule', () => {
  assert.match(run({}).problems.join('\n'), /ni AppImage ni build TestFlight/);
  const served = run({ testflight: true, build: 100 }).manifest;
  for (const build of [100, 99]) {
    assert.match(run({ previous: served, build, testflight: true, now: 2000 }).problems.join('\n'), /build TestFlight .* ne dépasse pas celui en service \(100\)/);
  }
  assert.match(run({ previous: served, build: 101, testflight: true, now: 1000 }).problems.join('\n'), /issuedAt/);
  assert.match(run({ previous: { ...served, channel: 'beta' }, build: 101, testflight: true, now: 2000 }).problems.join('\n'), /canal « beta »/);
  assert.match(run({ previous: served, version: '1.49.0', build: 101, testflight: true, now: 2000 }).problems.join('\n'), /TestFlight sert déjà 1\.50\.0/);
  assert.match(run({ testflight: true, build: 0 }).problems.join('\n'), /build .* absent ou mal formé/);
});

test('avant publication : l\'app doit relire le MÊME build TestFlight', () => {
  const decided = run({ testflight: true, build: 100 }).manifest;
  const read = { version: '1.50.0', build: 0, channel: 'dev', level: 'normal', issuedAt: 1000, assets: {}, stores: { [TESTFLIGHT_STORE]: { ...decided.stores.testflight } } };
  assert.deepEqual(reviewProblems({ decided, readBack: { ok: true, manifest: read }, downloads: {} }), []);
  read.stores.testflight.build = 99;
  assert.match(reviewProblems({ decided, readBack: { ok: true, manifest: read }, downloads: {} }).join('\n'), /boutique « testflight » : l'app ne lit pas/);
});

test('le script : macOS seul, puis le contrôle du paquet et la relecture du verdict TestFlight', () => {
  const script = fileURLToPath(new URL('../desktop-feed-dev.mjs', import.meta.url));
  const dir = mkdtempSync(join(tmpdir(), 'feed-tf-'));
  const key = generateKeyPairSync('ed25519').privateKey.export({ type: 'pkcs8', format: 'pem' });
  const env = { ...process.env, SIGNING_KEY: key, PUBLIC_KEYS: `t:${publicKeyOf(key)}`, GITHUB_REPOSITORY: 'Knaox/Tentacle-TV' };
  const node = (args) => spawnSync(process.execPath, [script, ...args], { env, encoding: 'utf8' });
  const decided = node(['decide', '--version', '1.50.0', '--build', '100', '--sha', 'abc', '--testflight', '--out', join(dir, 'out')]);
  assert.equal(decided.status, 0, decided.stdout + decided.stderr);
  const opened = openEnvelope(readFileSync(join(dir, 'out', 'dev.json'), 'utf8'), { t: publicKeyOf(key) });
  assert.equal(opened.manifest.stores.testflight.build, 100);
  const plan = JSON.parse(readFileSync(join(dir, 'out', 'plan.json'), 'utf8'));
  assert.deepEqual([plan.asset, plan.url, plan.testflight], [null, null, { previousVersion: '1.50.0', previousBuild: 99 }]);
  // Le paquet macOS construit : le canal dev et CE build, sinon refus avant l'envoi à Apple.
  writeFileSync(join(dir, 'info.json'), JSON.stringify({ schema: 1, jellyfinDirect: true, build: 100, updateChannel: 'dev' }));
  assert.equal(node(['built', '--build-info', join(dir, 'info.json'), '--build', '100']).status, 0);
  assert.match(node(['built', '--build-info', join(dir, 'info.json'), '--build', '101']).stdout, /porte le build 100, le run publie 101/);
  // La relecture : un appareil au build d'avant doit se voir proposer TestFlight et le retour à l'App Store.
  const back = (verdict) => {
    writeFileSync(join(dir, 'back.json'), JSON.stringify({ ok: true, manifest: { ...opened.manifest, level: 'normal' }, verdict }));
    return node(['review', '--decided', join(dir, 'out', 'decided.json'), '--plan', join(dir, 'out', 'plan.json'), '--read-back-testflight', join(dir, 'back.json')]);
  };
  assert.equal(back({ prompt: 'propose', release: '1.50.0+100', action: 'openStore', stableExit: true }).status, 0);
  assert.match(back({ prompt: 'propose', release: '1.50.0+100', action: 'install', stableExit: false }).stdout, /TestFlight : une app au build d'avant ne prendrait pas/);
  assert.match(back({ prompt: 'none', release: '' }).stdout, /ne prendrait pas/);
});
