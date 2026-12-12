// Le cran DEV du bureau : la version ne bouge pas, le build monte — et rien de ce qui n'est pas
// sûr ne part (build qui recule, clé qui ne correspond pas, paquet d'un autre build).
import assert from 'node:assert/strict';
import { execFileSync, spawnSync } from 'node:child_process';
import { generateKeyPairSync } from 'node:crypto';
import { mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { deliveryManifest, reviewProblems } from '../lib/desktop-feed.mjs';
import {
  DEV_FEED_ASSET, builtPackageProblems, devAssetName, devAssetUrl, devFeedUrl, devNotes, parsePublicKeys,
  prunableAssets, signingKey,
} from '../lib/desktop-feed-dev.mjs';
import { openEnvelope, publicKeyOf } from '../lib/desktop-feed-sign.mjs';

const SHA = 'a'.repeat(64);
const KEY = 'linux-x86_64-appimage';
const REPO = 'Knaox/Tentacle-TV';
const dev = (over = {}) => ({
  version: '1.50.0', build: 1538123, channel: 'dev', level: 'normal', previous: null, targets: [KEY],
  assets: { [KEY]: { url: devAssetUrl(REPO, 'x.AppImage'), sha256: SHA, size: 1000 } },
  notes: { fr: 'dev', en: 'dev' }, now: 2000, ...over,
});
const pem = () => generateKeyPairSync('ed25519').privateKey.export({ type: 'pkcs8', format: 'pem' });

test('canal dev : le manifeste porte le build, la version peut rester la même', () => {
  const first = deliveryManifest(dev());
  assert.deepEqual(first.problems, []);
  assert.equal(first.manifest.build, 1538123);
  assert.equal(first.manifest.channel, 'dev');
  assert.equal(first.manifest.severity, 'minor');
  // Le paquet suivant : MÊME version, build supérieur — permis.
  const next = deliveryManifest(dev({ build: 1538124, previous: first.manifest, now: 3000 }));
  assert.deepEqual(next.problems, []);
  assert.equal(next.manifest.version, '1.50.0');
  // Une version de plus sur le canal dev (versions.json a bougé) : permis aussi.
  assert.deepEqual(deliveryManifest(dev({ version: '1.51.0', build: 1538125, previous: next.manifest, now: 4000 })).problems, []);
});

test('canal dev : build absent, mal formé, égal ou inférieur → refus', () => {
  const problems = (over) => deliveryManifest(dev(over)).problems.join('\n');
  for (const build of [undefined, 0, -3, 1.5, '1538123', Number.NaN]) {
    assert.match(problems({ build }), /numéro de build .* absent ou mal formé/, String(build));
  }
  const previous = deliveryManifest(dev()).manifest;
  assert.match(problems({ previous, now: 3000 }), /build 1538123 ne dépasse pas celui en service \(1538123\)/);
  assert.match(problems({ previous, build: 1538000, now: 3000 }), /ne dépasse pas celui en service/);
  // Les refus de toujours tiennent : date qui recule, version qui recule, autre canal.
  assert.match(problems({ previous, build: 1538124, now: 2000 }), /issuedAt/);
  assert.match(problems({ previous, build: 1538124, version: '1.49.0', now: 3000 }), /sert déjà 1\.50\.0/);
  assert.match(problems({ previous: { ...previous, channel: 'beta' }, build: 1538124, now: 3000 }), /canal « beta »/);
});

test('canal dev : ni « important » ni plancher de version — l\'obligatoire passe par le plancher des builds', () => {
  const problems = (over) => deliveryManifest(dev({ reason: { fr: 'x', en: 'x' }, ...over })).problems.join('\n');
  assert.match(problems({ level: 'important' }), /niveau « important » refusé/);
  assert.equal(problems({ level: 'mandatory' }), '');
  assert.match(problems({ mandatoryBelow: '1.50.0' }), /aucun plancher de version/);
  assert.match(problems({ previous: { ...deliveryManifest(dev()).manifest, minVersion: '1.49.0' }, build: 1538124, now: 3000 }), /aucun plancher de version/);
});

test('stable : le build n\'est ni exigé ni écrit — rien n\'y change', () => {
  const without = deliveryManifest(dev({ channel: 'stable', build: undefined }));
  const withBuild = deliveryManifest(dev({ channel: 'stable', build: 1538123 }));
  assert.deepEqual(without.problems, []);
  assert.deepEqual(withBuild.manifest, without.manifest);
  assert.equal('build' in without.manifest, false);
  // Une même version relivrée n'y est pas « un build de plus » : les niveaux y restent permis.
  assert.deepEqual(deliveryManifest(dev({ channel: 'stable', build: undefined, level: 'important' })).problems, []);
});

test('beta compte le build comme dev (12/12), mais garde les niveaux d\'une livraison', () => {
  assert.match(deliveryManifest(dev({ channel: 'beta', build: undefined })).problems.join(), /canal beta : numéro de build/);
  const withBuild = deliveryManifest(dev({ channel: 'beta', build: 1538123 }));
  assert.deepEqual(withBuild.problems, []);
  assert.equal(withBuild.manifest.build, 1538123);
  assert.deepEqual(deliveryManifest(dev({ channel: 'beta', build: 1538123, level: 'important' })).problems, []);
});

test('avant publication : l\'app doit relire le MÊME build', () => {
  const { manifest: decided } = deliveryManifest(dev());
  const readBack = { ok: true, manifest: { version: '1.50.0', build: 1538123, channel: 'dev', level: 'normal', issuedAt: 2000, assets: decided.assets, stores: {} } };
  const downloads = { [KEY]: { sha256: SHA, size: 1000 } };
  assert.deepEqual(reviewProblems({ decided, readBack, downloads }), []);
  readBack.manifest.build = 0;
  assert.match(reviewProblems({ decided, readBack, downloads }).join('\n'), /build : l'app lit « 0 », la décision était « 1538123 »/);
  // Un flux stable relu (l'app y dit « build 0 ») ne déclenche rien.
  const { manifest: stable } = deliveryManifest(dev({ channel: 'stable', build: undefined }));
  const stableRead = { ok: true, manifest: { ...readBack.manifest, build: 0, channel: 'stable' } };
  assert.deepEqual(reviewProblems({ decided: stable, readBack: stableRead, downloads }), []);
});

test('la Release roulante : une adresse stable pour le flux, un nom par build, les 3 derniers gardés', () => {
  assert.equal(devFeedUrl(REPO), 'https://github.com/Knaox/Tentacle-TV/releases/download/desktop-dev/dev.json');
  const name = devAssetName({ version: '1.50.0', build: 1538123, key: KEY });
  assert.equal(name, 'Tentacle_TV-1.50.0-b1538123-x86_64.AppImage');
  assert.equal(devAssetName({ version: '1.50.0', build: 7, key: 'linux-arm64-appimage' }), 'Tentacle_TV-1.50.0-b7-aarch64.AppImage');
  assert.throws(() => devAssetName({ version: '1.50.0', build: 7, key: 'macos-arm64' }), /AppImage/);
  assert.throws(() => devAssetName({ version: '1.50', build: 7, key: KEY }), /version illisible/);
  assert.throws(() => devAssetName({ version: '1.50.0', build: 0, key: KEY }), /build illisible/);
  assert.throws(() => devFeedUrl('pas un dépôt'), /dépôt illisible/);
  const assets = [DEV_FEED_ASSET, 'SHA256SUMS', ...[5, 4, 3, 2, 1].map((build) => devAssetName({ version: '1.50.0', build, key: KEY })),
    devAssetName({ version: '1.49.0', build: 2, key: 'linux-arm64-appimage' })];
  assert.deepEqual(prunableAssets(assets, 5), ['Tentacle_TV-1.50.0-b2-x86_64.AppImage', 'Tentacle_TV-1.50.0-b1-x86_64.AppImage', 'Tentacle_TV-1.49.0-b2-aarch64.AppImage']);
  // Le build du run ne part jamais, même s'il n'est pas le plus grand (deux runs croisés).
  assert.equal(prunableAssets(assets, 1).includes('Tentacle_TV-1.50.0-b1-x86_64.AppImage'), false);
});

test('la clé qui signe doit être une de celles que les apps compilent', () => {
  const [mine, other] = [pem(), pem()];
  const publicKeys = `tentacle-2026:${publicKeyOf(mine)},secours:${publicKeyOf(other)}`;
  assert.deepEqual(parsePublicKeys(publicKeys), { 'tentacle-2026': publicKeyOf(mine), secours: publicKeyOf(other) });
  assert.deepEqual(parsePublicKeys('x:trop-court, :vide,sans-deux-points'), {});
  // L'identifiant se déduit du secret : à une rotation, on ne change que lui.
  assert.deepEqual(signingKey({ privatePem: mine, publicKeys }), { keyId: 'tentacle-2026', problems: [] });
  assert.deepEqual(signingKey({ privatePem: other, publicKeys }), { keyId: 'secours', problems: [] });
  const problems = (over) => {
    const { keyId, problems: list } = signingKey({ privatePem: mine, publicKeys, ...over });
    assert.equal(keyId, null);
    return list.join('\n');
  };
  assert.match(problems({ publicKeys: '' }), /aucune clé publique/);
  assert.match(problems({ privatePem: ' ' }), /clé de signature absente/);
  assert.match(problems({ privatePem: 'pas un PEM' }), /illisible/);
  assert.match(problems({ privatePem: pem() }), /n'est la moitié privée d'aucune clé compilée dans les apps \(tentacle-2026, secours\)/);
});

test('un paquet d\'un autre build, d\'un autre canal ou sans moteur ne se publie pas', () => {
  const info = { schema: 1, jellyfinDirect: false, build: 1538123, updateChannel: 'dev' };
  assert.deepEqual(builtPackageProblems({ info, build: 1538123 }), []);
  assert.match(builtPackageProblems({ info, build: 1538124 }).join('\n'), /porte le build 1538123, le run publie 1538124/);
  assert.match(builtPackageProblems({ info: { ...info, updateChannel: null }, build: 1538123 }).join('\n'), /moteur éteint/);
  assert.match(builtPackageProblems({ info: { ...info, updateChannel: 'stable' }, build: 1538123 }).join('\n'), /canal « stable »/);
  assert.match(builtPackageProblems({ info: null, build: 1 }).join('\n'), /illisible/);
  assert.match(devNotes({ version: '1.50.0', build: 7, sha: '0123456789abcdef', ref: 'dev' }).fr, /build 7 — commit 01234567 \(dev\)/);
});

test('le script : pré-vol, décision signée, relecture — et le refus d\'un build qui ne monte pas', () => {
  const script = fileURLToPath(new URL('../desktop-feed-dev.mjs', import.meta.url));
  const dir = mkdtempSync(join(tmpdir(), 'feed-dev-'));
  const key = pem();
  const env = { ...process.env, SIGNING_KEY: key, PUBLIC_KEYS: `tentacle-test:${publicKeyOf(key)}`, GITHUB_REPOSITORY: REPO };
  const run = (args, extra = {}) => spawnSync(process.execPath, [script, ...args], { env: { ...env, ...extra }, encoding: 'utf8' });
  assert.match(run(['preflight']).stdout, /^feed=https:\/\/github\.com\/Knaox\/Tentacle-TV\/releases\/download\/desktop-dev\/dev\.json\nchannel=dev\nkey_id=tentacle-test\n$/);
  const refused = run(['preflight'], { SIGNING_KEY: pem() });
  assert.equal(refused.status, 1);
  assert.match(refused.stdout, /::error::cran dev : le secret .* n'est la moitié privée d'aucune clé/);

  writeFileSync(join(dir, 'app.AppImage'), 'ELF de banc');
  const decide = (build, more = []) => {
    writeFileSync(join(dir, 'build-info.json'), JSON.stringify({ schema: 1, jellyfinDirect: false, build, updateChannel: 'dev' }));
    return run(['decide', '--appimage', join(dir, 'app.AppImage'), '--build-info', join(dir, 'build-info.json'),
      '--version', '1.50.0', '--build', String(build), '--sha', 'abcdef0123456789', '--ref', 'dev', '--out', join(dir, `out-${build}`), ...more]);
  };
  const first = decide(100);
  assert.equal(first.status, 0, first.stdout + first.stderr);
  const feed = join(dir, 'out-100', DEV_FEED_ASSET);
  const opened = openEnvelope(readFileSync(feed, 'utf8'), parsePublicKeys(env.PUBLIC_KEYS));
  assert.equal(opened.ok, true);
  assert.equal(opened.manifest.build, 100);
  assert.equal(opened.manifest.assets[KEY].url, 'https://github.com/Knaox/Tentacle-TV/releases/download/desktop-dev/Tentacle_TV-1.50.0-b100-x86_64.AppImage');
  const plan = JSON.parse(readFileSync(join(dir, 'out-100', 'plan.json'), 'utf8'));
  assert.deepEqual([plan.asset, plan.previousVersion, plan.previousBuild, plan.release], ['Tentacle_TV-1.50.0-b100-x86_64.AppImage', '1.50.0', 99, '1.50.0+100']);
  // Par-dessus le flux en service : le même build est refusé, le suivant passe.
  assert.match(decide(100, ['--previous', feed]).stdout, /::error::canal dev : le build 100 ne dépasse pas/);
  // (issuedAt est en secondes : le run suivant n'arrive jamais dans la même seconde.)
  execFileSync(process.execPath, ['-e', 'setTimeout(() => {}, 1100)']);
  const second = decide(101, ['--previous', feed]);
  assert.equal(second.status, 0, second.stdout);
  assert.equal(JSON.parse(readFileSync(join(dir, 'out-101', 'plan.json'), 'utf8')).previousBuild, 100);
  // Un flux en service signé par une clé inconnue : rien ne se publie par-dessus.
  writeFileSync(join(dir, 'build-info.json'), JSON.stringify({ schema: 1, jellyfinDirect: false, build: 102, updateChannel: 'dev' }));
  const other = pem();
  const rotated = { SIGNING_KEY: other, PUBLIC_KEYS: `tentacle-test:${publicKeyOf(other)}` };
  const stranger = run(['decide', '--appimage', join(dir, 'app.AppImage'), '--build-info', join(dir, 'build-info.json'), '--version', '1.50.0',
    '--build', '102', '--sha', 'abcdef0', '--previous', feed, '--out', join(dir, 'out-x')], rotated);
  assert.match(stranger.stdout, /ne s'ouvre pas \(bad_signature\)/);
  assert.equal(opened.keyId, 'tentacle-test');

  // La relecture : ce que l'app comprend (simulé ici), l'archive en ligne, et le verdict attendu.
  const decided = JSON.parse(readFileSync(join(dir, 'out-101', 'decided.json'), 'utf8'));
  const readBack = { ok: true, manifest: { ...decided, level: 'normal', stores: {} }, verdict: { prompt: 'propose', release: '1.50.0+101' } };
  writeFileSync(join(dir, 'read-back.json'), JSON.stringify(readBack));
  const review = (file, back = 'read-back.json') => run(['review', '--decided', join(dir, 'out-101', 'decided.json'), '--plan', join(dir, 'out-101', 'plan.json'), '--read-back', join(dir, back), '--downloaded', file]);
  assert.equal(review(join(dir, 'out-101', plan.asset.replace('b100', 'b101'))).status, 0);
  writeFileSync(join(dir, 'other.AppImage'), 'autre chose');
  assert.match(review(join(dir, 'other.AppImage')).stdout, /n'a pas l'empreinte signée/);
  writeFileSync(join(dir, 'none.json'), JSON.stringify({ ...readBack, verdict: { prompt: 'none', release: '' } }));
  assert.match(review(join(dir, 'out-101', plan.asset.replace('b100', 'b101')), 'none.json').stdout, /ne prendrait pas ce paquet/);
  assert.equal(run(['prune', '--build', '5']).status, 0);
});
