// Le flux de LIVRAISON du bureau sous Linux (crans test → `beta`, store → `stable`) : les vraies
// archives de la Release, chacune à sa clé ; rien ne part si le paquet ne lit pas ce canal, si une
// archive manque ou si ce qui est en ligne n'a pas l'empreinte signée.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { createHash, generateKeyPairSync } from 'node:crypto';
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { deliveryManifest } from '../lib/desktop-feed.mjs';
import {
  RELEASE_MANDATORY_REASON, assetKeyOf, builtForChannel, parseDefaults, readBackDevice, releaseAssetUrl, releaseAssets, releaseChannel,
  releaseFeedFile, releaseFeedUrl, verdictProblems,
} from '../lib/desktop-feed-release.mjs';
import { openEnvelope, publicKeyOf } from '../lib/desktop-feed-sign.mjs';

const ROOT = fileURLToPath(new URL('../../..', import.meta.url));
const REPO = 'Knaox/Tentacle-TV';
const TAG = 'desktop-v1.50.0';
const NAMES = {
  'linux-x86_64-appimage': 'Tentacle_TV-1.50.0-x86_64.AppImage',
  'linux-x86_64-deb': 'tentacle-tv_1.50.0_amd64.deb',
  'linux-x86_64-rpm': 'tentacle-tv_1.50.0_x86_64.rpm',
  'linux-x86_64-pacman': 'tentacle-tv_1.50.0_x64.pkg.tar.zst',
};
const sha = (i) => String(i).repeat(64).slice(0, 64);
const sumsOf = (names) => names.map((name, i) => `${sha(i + 1)}  ${name}`).join('\n');
const listingOf = (names) => names.map((name, i) => ({ name, size: 1000 + i }));
const all = Object.values(NAMES);

test('cran → canal, fichier et adresse compilée (update-defaults.env du dépôt)', () => {
  assert.equal(releaseChannel('test'), 'beta');
  assert.equal(releaseChannel('store'), 'stable');
  for (const cran of ['dev', 'build', '', undefined]) assert.throws(() => releaseChannel(cran), /crans test et store/);
  assert.equal(releaseFeedFile('stable'), 'updates/desktop/stable.json');
  const base = parseDefaults(readFileSync(join(ROOT, 'apps/desktop/packaging/update-defaults.env'), 'utf8')).TENTACLE_UPDATE_FEED_BASE;
  assert.equal(releaseFeedUrl(base, 'stable'), 'https://raw.githubusercontent.com/Knaox/Tentacle-TV/main/updates/desktop/stable.json');
  assert.equal(releaseFeedUrl(base, 'beta'), 'https://raw.githubusercontent.com/Knaox/Tentacle-TV/main/updates/desktop/beta.json');
  for (const bad of ['', 'http://x.org/u', 'https://x.org/u/', undefined]) assert.throws(() => releaseFeedUrl(bad, 'beta'));
  assert.deepEqual(parseDefaults('# c\nA="x y"\nB=z\nexport C=1\nD=\'q\''), { A: 'x y', B: 'z', D: 'q' });
});

test('chaque paquet du contrat a sa clé d\'archive ; le reste n\'en a pas', () => {
  for (const [key, name] of Object.entries(NAMES)) assert.equal(assetKeyOf(name, '1.50.0'), key, name);
  assert.equal(assetKeyOf('Tentacle_TV-1.50.0-aarch64.AppImage', '1.50.0'), 'linux-arm64-appimage');
  for (const name of ['Tentacle_TV-1.49.0-x86_64.AppImage', 'tentacle-tv_1.5000_amd64.deb', 'tentacle-tv-1.50.0-x86_64.tar.gz',
    'build-info.json', 'tentacle-tv_1.50.0_amd64.deb.sig']) {
    assert.equal(assetKeyOf(name, '1.50.0'), null, name);
  }
});

test('les archives : adresse de la Release, empreinte des sommes, taille annoncée', () => {
  const { assets, problems } = releaseAssets({ sums: sumsOf(all), listing: listingOf(all), repo: REPO, tag: TAG, version: '1.50.0' });
  assert.deepEqual(problems, []);
  assert.deepEqual(Object.keys(assets).sort(), Object.keys(NAMES).sort());
  assert.deepEqual(assets['linux-x86_64-deb'], {
    url: `https://github.com/${REPO}/releases/download/${TAG}/tentacle-tv_1.50.0_amd64.deb`, sha256: sha(2), size: 1001,
    name: 'tentacle-tv_1.50.0_amd64.deb',
  });
  assert.equal(releaseAssetUrl(REPO, TAG, 'a b.deb'), `https://github.com/${REPO}/releases/download/${TAG}/a%20b.deb`);
  // Un format absent de la Release n'est pas inventé : seuls ceux des sommes entrent.
  const two = releaseAssets({ sums: sumsOf(all.slice(0, 2)), listing: listingOf(all), repo: REPO, tag: TAG, version: '1.50.0' });
  assert.deepEqual(Object.keys(two.assets).sort(), ['linux-x86_64-appimage', 'linux-x86_64-deb']);
});

test('les archives : tout écart est un refus', () => {
  const problems = (sums, listing = listingOf(all)) => releaseAssets({ sums, listing, repo: REPO, tag: TAG, version: '1.50.0' }).problems.join('\n');
  assert.match(problems(''), /SHA256SUMS vide/);
  assert.match(problems(sumsOf([...all, 'tentacle-tv_1.49.0_amd64.deb'])), /n'est pas un paquet Linux de la version 1\.50\.0/);
  assert.match(problems(sumsOf([...all, 'tentacle-tv_1.50.0-1_amd64.deb'])), /deux fichiers pour l'archive « linux-x86_64-deb »/);
  assert.match(problems(sumsOf(all), listingOf(all.slice(1))), /dans SHA256SUMS mais pas dans la Release/);
  assert.match(problems(sumsOf(all), all.map((name) => ({ name, size: 0 }))), /n'en annonce pas la taille/);
  assert.match(problems(sumsOf(all.slice(1))), /aucune AppImage/);
});

test('le paquet construit doit lire CE canal, à cette version', () => {
  assert.deepEqual(builtForChannel({ info: { updateChannel: 'stable', version: '1.50.0' }, channel: 'stable', version: '1.50.0' }), []);
  assert.match(builtForChannel({ info: { updateChannel: 'beta' }, channel: 'stable', version: '1.50.0' }).join(), /canal « beta », pas « stable »/);
  assert.match(builtForChannel({ info: { updateChannel: null }, channel: 'beta', version: '1.50.0' }).join(), /moteur éteint/);
  assert.match(builtForChannel({ info: { updateChannel: 'beta', version: '1.49.0' }, channel: 'beta', version: '1.50.0' }).join(), /porte la version 1\.49\.0/);
  assert.match(builtForChannel({ info: null, channel: 'beta', version: '1.50.0' }).join(), /illisible/);
});

test('la règle se joue depuis le flux d\'avant ; plancher et importante reportés changent l\'attendu', () => {
  const decided = { version: '1.51.0', severity: 'minor' };
  assert.deepEqual(readBackDevice({ decided, previous: { version: '1.50.0' } }), { current: '1.50.0', expected: 'propose' });
  assert.deepEqual(readBackDevice({ decided, previous: null }), { current: '1.50.0', expected: 'propose' });
  assert.equal(readBackDevice({ decided: { version: '1.51.3' }, previous: null }).current, '1.51.2');
  assert.equal(readBackDevice({ decided: { version: '1.51.0' }, previous: { version: '1.51.0' } }).current, '1.50.0');
  assert.equal(readBackDevice({ decided: { version: '2.0.0' }, previous: null }).current, '1.0.0');
  assert.equal(readBackDevice({ decided: { ...decided, minVersion: '1.50.5' }, previous: { version: '1.50.0' } }).expected, 'block');
  assert.equal(readBackDevice({ decided: { ...decided, majorSince: '1.50.5' }, previous: { version: '1.50.0' } }).expected, 'insist');
  const plan = { current: '1.50.0', expected: 'propose' };
  const ok = { verdict: { prompt: 'propose', release: '1.51.0' } };
  const two = { version: '1.51.0', assets: { a: {}, b: {} } };
  assert.deepEqual(verdictProblems({ decided: two, plan, readBacks: { a: ok, b: ok } }), []);
  assert.match(verdictProblems({ decided: two, plan, readBacks: { a: ok } }).join(), /« b » : la règle de l'app n'a pas été jouée/);
  assert.match(verdictProblems({ decided: two, plan, readBacks: { a: ok, b: { verdict: { prompt: 'none', release: '' } } } }).join(),
    /ne prendrait pas 1\.51\.0/);
});

test('le plancher et la dernière importante en service sont REPORTÉS, le niveau reste normal', () => {
  const base = {
    channel: 'stable', level: 'normal', targets: ['linux-x86_64-deb'],
    assets: { 'linux-x86_64-deb': { url: 'https://github.com/x/y/z.deb', sha256: sha(1), size: 3 } }, notes: { fr: 'a', en: 'b' },
  };
  const previous = { version: '1.50.0', channel: 'stable', minVersion: '1.50.0', majorSince: '1.50.0', issuedAt: 10 };
  const { problems, manifest } = deliveryManifest({ ...base, version: '1.51.0', previous, now: 20 });
  assert.deepEqual(problems, []);
  assert.equal(manifest.severity, 'minor');
  assert.equal(manifest.minVersion, '1.50.0');
  assert.equal(manifest.majorSince, '1.50.0');
  assert.equal(manifest.build, undefined);
  assert.match(deliveryManifest({ ...base, version: '1.51.0', previous: { ...previous, channel: 'beta' }, now: 20 }).problems.join(), /canal « beta »/);
});

test('beta compte le build comme dev : écrit, jamais en recul, relu depuis le build d\'avant (12/12)', () => {
  const base = {
    channel: 'beta', level: 'normal', targets: ['linux-x86_64-appimage'],
    assets: { 'linux-x86_64-appimage': { url: 'https://github.com/x/y/a.AppImage', sha256: sha(1), size: 3 } }, notes: { fr: 'a', en: 'b' },
  };
  const previous = { version: '1.52.0', build: 1548788, channel: 'beta', issuedAt: 10 };
  // Une re-livraison sous le même numéro : le build est écrit.
  const { problems, manifest } = deliveryManifest({ ...base, version: '1.52.0', build: 1549100, previous, now: 20 });
  assert.deepEqual(problems, []);
  assert.equal(manifest.build, 1549100);
  // Sans build, ou un build qui recule à version égale : refus.
  assert.match(deliveryManifest({ ...base, version: '1.52.0', previous, now: 20 }).problems.join(), /canal beta : numéro de build/);
  assert.match(deliveryManifest({ ...base, version: '1.52.0', build: 1540000, previous, now: 20 }).problems.join(), /recule/);
  // La relance du même run (même build) passe ; `stable` n'écrit toujours aucun build.
  assert.deepEqual(deliveryManifest({ ...base, version: '1.52.0', build: 1548788, previous, now: 20 }).problems, []);
  const stable = deliveryManifest({ ...base, channel: 'stable', version: '1.52.0', build: 1549100, previous: null, now: 20 });
  assert.equal(stable.manifest.build, undefined);
  // La règle se joue depuis le build d'avant, et l'app doit nommer la sortie « version+build ».
  const plan = readBackDevice({ decided: manifest, previous });
  assert.deepEqual(plan, { current: '1.52.0', currentBuild: 1548788, expected: 'propose' });
  const ok = { verdict: { prompt: 'propose', release: '1.52.0+1549100' } };
  const keys = { 'linux-x86_64-appimage': ok };
  assert.deepEqual(verdictProblems({ decided: manifest, plan, readBacks: keys }), []);
  const bare = { 'linux-x86_64-appimage': { verdict: { prompt: 'propose', release: '1.52.0' } } };
  assert.match(verdictProblems({ decided: manifest, plan, readBacks: bare }).join(), /ne prendrait pas 1\.52\.0\+1549100/);
});

// ── Le script, de bout en bout, avec une clé jetable ──────────────────────────────────────────
const script = join(ROOT, '.github/scripts/desktop-feed-release.mjs');
const pem = generateKeyPairSync('ed25519').privateKey.export({ type: 'pkcs8', format: 'pem' });
const env = { ...process.env, SIGNING_KEY: pem, PUBLIC_KEYS: `tentacle-test:${publicKeyOf(pem)}`, GITHUB_REPOSITORY: REPO };
const run = (args, extra = {}) => spawnSync(process.execPath, [script, ...args], { cwd: ROOT, env: { ...env, ...extra }, encoding: 'utf8' });

// De vrais fichiers : leurs sommes et leurs tailles sont celles que la Release annoncerait.
function bench(names = all) {
  const dir = mkdtempSync(join(tmpdir(), 'feed-release-'));
  mkdirSync(join(dir, 'pkg'));
  const sums = [];
  const listing = [];
  for (const name of names) {
    const bytes = `paquet ${name}`.repeat(10);
    writeFileSync(join(dir, 'pkg', name), bytes);
    sums.push(`${createHash('sha256').update(bytes).digest('hex')}  ${name}`);
    listing.push({ name, size: Buffer.byteLength(bytes) });
  }
  writeFileSync(join(dir, 'SHA256SUMS'), `${sums.join('\n')}\n`);
  writeFileSync(join(dir, 'listing.json'), JSON.stringify({ assets: listing }));
  writeFileSync(join(dir, 'build-info.json'), JSON.stringify({ schema: 1, version: '1.50.0', updateChannel: 'stable' }));
  writeFileSync(join(dir, 'desktop.md'), '## [1.50.0]\n### FR\n- **Nouveau** bureau\n### EN\n- **New** desktop\n');
  return dir;
}
const decide = (dir, extra = []) => run(['decide', '--cran', 'store', '--version', '1.50.0', '--tag', TAG, '--sums', join(dir, 'SHA256SUMS'),
  '--listing', join(dir, 'listing.json'), '--build-info', join(dir, 'build-info.json'), '--changelog', join(dir, 'desktop.md'),
  '--previous', join(dir, 'absent.json'), '--out', join(dir, 'out'), ...extra]);

test('script : pré-vol (clé, adresse, décision à blanc) et refus sans clé', () => {
  const ok = run(['preflight', '--cran', 'test', '--version', '1.50.0', '--previous', '/nulle/part.json']);
  assert.equal(ok.status, 0, ok.stdout + ok.stderr);
  assert.match(ok.stdout, /^feed=https:\/\/raw\.githubusercontent\.com\/Knaox\/Tentacle-TV\/main\/updates\/desktop\/beta\.json$/m);
  assert.match(ok.stdout, /^channel=beta$/m);
  assert.match(ok.stdout, /^key_id=tentacle-test$/m);
  const nokey = run(['preflight', '--cran', 'store', '--version', '1.50.0', '--previous', '/nulle/part.json'], { SIGNING_KEY: '' });
  assert.equal(nokey.status, 1);
  assert.match(nokey.stdout, /::error::flux stable : clé de signature absente/);
  assert.equal(run(['preflight', '--cran', 'dev', '--version', '1.50.0']).status, 1);
});

test('script : décide, signe, puis la relecture et le retéléchargement ferment la porte', () => {
  const dir = bench();
  const decided = decide(dir);
  assert.equal(decided.status, 0, decided.stdout + decided.stderr);
  const envelope = readFileSync(join(dir, 'out/stable.json'), 'utf8');
  const opened = openEnvelope(envelope, { 'tentacle-test': publicKeyOf(pem) });
  assert.equal(opened.ok, true);
  assert.deepEqual(Object.keys(opened.manifest.assets).sort(), Object.keys(NAMES).sort());
  assert.equal(opened.manifest.channel, 'stable');
  assert.equal(opened.manifest.notes.fr, '• Nouveau bureau');
  assert.equal(opened.manifest.notesUrl, `https://github.com/${REPO}/releases/tag/${TAG}`);
  const plan = JSON.parse(readFileSync(join(dir, 'out/plan.json'), 'utf8'));
  assert.deepEqual(plan, { channel: 'stable', file: 'updates/desktop/stable.json', keys: Object.keys(opened.manifest.assets), current: '1.49.0', expected: 'propose' });

  // Ce que rendrait `tentacle-update-verify` (manifeste relu + verdict), et les archives retéléchargées.
  const manifest = JSON.parse(readFileSync(join(dir, 'out/decided.json'), 'utf8'));
  mkdirSync(join(dir, 'back'));
  mkdirSync(join(dir, 'down'));
  const readBack = { ok: true, manifest: { ...manifest, level: 'normal' }, verdict: { prompt: 'propose', release: '1.50.0' } };
  for (const key of plan.keys) writeFileSync(join(dir, 'back', `${key}.json`), JSON.stringify(readBack));
  const review = () => run(['review', '--decided', join(dir, 'out/decided.json'), '--plan', join(dir, 'out/plan.json'),
    '--read-back', join(dir, 'back'), '--downloaded', join(dir, 'down')]);
  // Rien de retéléchargé : refus.
  assert.match(review().stdout, /pas retéléchargée avant publication/);
  // Les archives en ligne, identiques à celles décidées : publiable.
  for (const key of plan.keys) writeFileSync(join(dir, 'down', key), readFileSync(join(dir, 'pkg', NAMES[key])));
  const good = review();
  assert.equal(good.status, 0, good.stdout + good.stderr);
  assert.match(good.stdout, /archives en ligne conformes : 1\.50\.0 \(propose depuis 1\.49\.0\)/);
  // La règle de l'app qui ne propose rien pour une archive : refus.
  writeFileSync(join(dir, 'back', 'linux-x86_64-rpm.json'), JSON.stringify({ ...readBack, verdict: { prompt: 'none', release: '' } }));
  assert.match(review().stdout, /« linux-x86_64-rpm » : un appareil en 1\.49\.0 ne prendrait pas 1\.50\.0/);
  writeFileSync(join(dir, 'back', 'linux-x86_64-rpm.json'), JSON.stringify(readBack));
  // Des octets qui n'ont pas l'empreinte signée : refus.
  writeFileSync(join(dir, 'down', 'linux-x86_64-deb'), 'autre chose');
  const tampered = review();
  assert.equal(tampered.status, 1);
  assert.match(tampered.stdout, /« linux-x86_64-deb » : ce qui est en ligne .* n'a pas l'empreinte signée/);
});

test('script : obligatoire, le flux porte son plancher et sa raison, et un appareil plus ancien doit BLOQUER', () => {
  const dir = bench();
  const decided = decide(dir, ['--mandatory']);
  assert.equal(decided.status, 0, decided.stdout + decided.stderr);
  assert.match(decided.stdout, /1\.50\.0, OBLIGATOIRE .* depuis 1\.49\.0 : « block »/);
  const manifest = JSON.parse(readFileSync(join(dir, 'out/decided.json'), 'utf8'));
  // Un plancher, pas un niveau : la livraison normale suivante le reporte, l'obligatoire ne se perd pas.
  assert.deepEqual([manifest.minVersion, manifest.severity], ['1.50.0', 'minor']);
  assert.deepEqual(manifest.reason, { ...RELEASE_MANDATORY_REASON });
  assert.equal(JSON.parse(readFileSync(join(dir, 'out/plan.json'), 'utf8')).expected, 'block');
  // Sans la case : ni plancher ni raison.
  assert.equal(decide(dir).status, 0);
  const normal = JSON.parse(readFileSync(join(dir, 'out/decided.json'), 'utf8'));
  assert.deepEqual([normal.minVersion, normal.reason], [undefined, undefined]);
  const preflight = run(['preflight', '--cran', 'store', '--version', '1.50.0', '--mandatory', '--previous', '/nulle/part.json']);
  assert.equal(preflight.status, 0, preflight.stdout);
});

test('script : un second flux REPORTE ce qui est en service et ne recule jamais', () => {
  const dir = bench();
  assert.equal(decide(dir).status, 0);
  writeFileSync(join(dir, 'previous.json'), readFileSync(join(dir, 'out/stable.json')));
  const again = (extra) => run(['decide', '--cran', 'store', '--version', '1.50.0', '--tag', TAG, '--sums', join(dir, 'SHA256SUMS'),
    '--listing', join(dir, 'listing.json'), '--build-info', join(dir, 'build-info.json'), '--changelog', join(dir, 'desktop.md'),
    '--previous', join(dir, 'previous.json'), '--out', join(dir, 'out2')], extra);
  // Même seconde Unix : `issuedAt` ne dépasse pas celui en service.
  const sameSecond = again();
  if (sameSecond.status === 1) assert.match(sameSecond.stdout, /issuedAt/);
  // Un flux signé par une clé inconnue des apps ne s'ouvre pas : rien par-dessus.
  const other = generateKeyPairSync('ed25519').privateKey.export({ type: 'pkcs8', format: 'pem' });
  const stranger = again({ SIGNING_KEY: other, PUBLIC_KEYS: `autre:${publicKeyOf(other)}` });
  assert.equal(stranger.status, 1);
  assert.match(stranger.stdout, /le flux stable en service ne s'ouvre pas \(unknown_key\)/);
});

test('script : un paquet d\'un autre canal ou des sommes fausses ne se publient pas', () => {
  const dir = bench();
  writeFileSync(join(dir, 'build-info.json'), JSON.stringify({ schema: 1, version: '1.50.0', updateChannel: 'beta' }));
  const wrong = decide(dir);
  assert.equal(wrong.status, 1);
  assert.match(wrong.stdout, /lit le canal « beta », pas « stable »/);
  const noAppImage = bench(all.slice(1));
  assert.match(decide(noAppImage).stdout, /aucune AppImage/);
});
