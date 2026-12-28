// Au cran store, la BÊTA SUIT LA STABLE (28/12) : `beta.json` annonce les archives qui viennent de
// remplacer les siennes, sauf si la bêta en service est en avance. Sans cela, une app bêta se disait
// à jour une version derrière la stable, et son téléchargement ne retrouvait plus son empreinte.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { createHash, generateKeyPairSync } from 'node:crypto';
import { existsSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';
import { RELEASE_FEEDS_OF, betaAhead, releaseFeed } from '../lib/desktop-feed-release.mjs';
import { openEnvelope, publicKeyOf, signEnvelope } from '../lib/desktop-feed-sign.mjs';

const ROOT = fileURLToPath(new URL('../../..', import.meta.url));
const VERSION = '1.60.1';
const BUILD = 1573526;
const NAMES = [`Tentacle_TV-${VERSION}-x86_64.AppImage`, `tentacle-tv_${VERSION}_amd64.deb`];
const pem = generateKeyPairSync('ed25519').privateKey.export({ type: 'pkcs8', format: 'pem' });
const keys = { 'tentacle-test': publicKeyOf(pem) };

test('les flux d\'un cran : la stable puis la bêta au cran store, la bêta seule au cran test', () => {
  assert.deepEqual([...RELEASE_FEEDS_OF.store], ['stable', 'beta']);
  assert.deepEqual([...RELEASE_FEEDS_OF.test], ['beta']);
  assert.deepEqual([releaseFeed('store'), releaseFeed('store', 'beta'), releaseFeed('test')], ['stable', 'beta', 'beta']);
  assert.throws(() => releaseFeed('test', 'stable'), /ne publie pas le flux « stable »/);
  assert.throws(() => releaseFeed('store', 'dev'), /ne publie pas le flux « dev »/);
  assert.throws(() => releaseFeed('dev', 'beta'), /crans test et store/);
});

test('le workflow publie exactement ces flux, chacun dans la file de son canal', () => {
  const yml = readFileSync(join(ROOT, '.github/workflows/desktop.yml'), 'utf8');
  const job = yml.slice(yml.indexOf('\n  release-feed:\n'), yml.indexOf('\n  dev-feed-linux:\n'));
  const [, store, other] = job.match(/feed: \$\{\{ fromJSON\([^&]+== 'store' && '(\[[^']+\])' \|\| '(\[[^']+\])'\) \}\}/);
  assert.deepEqual(JSON.parse(store), [...RELEASE_FEEDS_OF.store]);
  assert.deepEqual(JSON.parse(other), [...RELEASE_FEEDS_OF.test]);
  assert.match(job, /group: desktop-feed-\$\{\{ matrix\.feed \}\}/);
  assert.match(job, /--feed "\$CHANNEL"/);
});

test('une bêta en avance : version plus haute, ou même version et build plus récent', () => {
  const ahead = (served) => betaAhead({ served, version: VERSION, build: BUILD });
  assert.equal(ahead({ version: '1.61.0', build: 1572000 }), true);
  assert.equal(ahead({ version: VERSION, build: BUILD + 1 }), true);
  // En retard, ou la relance du même run : la stable passe.
  for (const served of [null, { version: '1.60.0', build: BUILD + 9 }, { version: VERSION, build: 1571150 }, { version: VERSION, build: BUILD }]) {
    assert.equal(ahead(served), false, JSON.stringify(served));
  }
});

// ── Le script, avec une clé jetable et la Release telle que le cran store la laisse ───────────────
function decide(served, { args = [], info = {} } = {}) {
  const dir = mkdtempSync(join(tmpdir(), 'feed-beta-'));
  const file = (name, content) => {
    writeFileSync(join(dir, name), content);
    return join(dir, name);
  };
  const sums = NAMES.map((name) => `${createHash('sha256').update(`stable ${name}`).digest('hex')}  ${name}`);
  const previous = served ? file('beta.json', signEnvelope(served, pem, 'tentacle-test')) : join(dir, 'absent.json');
  const output = file('github-output', '');
  const result = spawnSync(process.execPath, [join(ROOT, '.github/scripts/desktop-feed-release.mjs'), 'decide',
    '--cran', 'store', '--feed', 'beta', '--version', VERSION, '--tag', `desktop-v${VERSION}`, '--sums', file('SHA256SUMS', `${sums.join('\n')}\n`),
    '--listing', file('listing.json', JSON.stringify({ assets: NAMES.map((name) => ({ name, size: 10 })) })),
    '--build-info', file('build-info.json', JSON.stringify({ schema: 1, version: VERSION, build: BUILD, updateChannel: 'stable', ...info })),
    '--changelog', file('desktop.md', `## [${VERSION}]\n### FR\n- Correctif\n### EN\n- Fix\n`),
    '--previous', previous, '--out', join(dir, 'out'), ...args,
  ], { cwd: ROOT, encoding: 'utf8', env: { ...process.env, SIGNING_KEY: pem, PUBLIC_KEYS: `tentacle-test:${keys['tentacle-test']}`, GITHUB_REPOSITORY: 'Knaox/Tentacle-TV', GITHUB_OUTPUT: output } });
  const out = join(dir, 'out/beta.json');
  return {
    ...result, output: readFileSync(output, 'utf8'), sums,
    manifest: existsSync(out) ? openEnvelope(readFileSync(out, 'utf8'), keys).manifest : null,
    plan: existsSync(out) ? JSON.parse(readFileSync(join(dir, 'out/plan.json'), 'utf8')) : null,
  };
}
const beta = (version, build) => ({
  version, build, channel: 'beta', severity: 'minor', issuedAt: 1798338086, notes: { fr: 'a', en: 'b' },
  assets: { 'linux-x86_64-appimage': { url: 'https://github.com/x/y/a.AppImage', sha256: 'a'.repeat(64), size: 3 } },
});

test('script : la 1.60.1 telle qu\'elle est sortie — la bêta reçoit le build et les empreintes de la stable', () => {
  const run = decide(beta(VERSION, 1571150));
  assert.equal(run.status, 0, run.stdout + run.stderr);
  assert.equal(run.output, 'publish=true\n');
  assert.deepEqual([run.manifest.channel, run.manifest.version, run.manifest.build], ['beta', VERSION, BUILD]);
  assert.equal(run.manifest.assets['linux-x86_64-appimage'].sha256, run.sums[0].split(' ')[0]);
  // La règle de l'app se joue depuis la bêta en service : même version, build d'avant.
  assert.deepEqual([run.plan.current, run.plan.currentBuild, run.plan.expected], [VERSION, 1571150, 'propose']);
});

test('script : une bêta en avance reste en service, et ce n\'est pas un échec', () => {
  const run = decide(beta('1.61.0', 1572000));
  assert.equal(run.status, 0, run.stdout + run.stderr);
  assert.equal(run.output, 'publish=false\n');
  assert.equal(run.manifest, null);
  assert.match(run.stdout, /::notice::Flux beta : 1\.61\.0\+1572000 est en avance sur 1\.60\.1\+1573526/);
});

test('script : une obligatoire vaut aussi pour les bêtas plus anciennes', () => {
  const run = decide(beta('1.60.0', 1569332), { args: ['--mandatory'] });
  assert.equal(run.status, 0, run.stdout + run.stderr);
  assert.equal(run.manifest.minVersion, VERSION);
  assert.equal(run.plan.expected, 'block');
});

test('script : le paquet doit lire le canal du CRAN, et porter son build', () => {
  const wrong = decide(null, { info: { updateChannel: 'beta' } });
  assert.equal(wrong.status, 1);
  assert.match(wrong.stdout, /lit le canal « beta », pas « stable »/);
  const unnumbered = decide(null, { info: { build: undefined } });
  assert.equal(unnumbered.status, 1);
  assert.match(unnumbered.stdout, /canal beta : numéro de build/);
});
