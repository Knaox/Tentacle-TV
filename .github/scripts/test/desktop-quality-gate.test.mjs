// Le bureau se CONSTRUIT pendant que la qualité tourne, mais ne PUBLIE rien sans son feu vert (`desktop.yml`, 27/12).
// Le premier essai lit le workflow : un job qui publie et n'attend personne le fait échouer, même écrit dans un an.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { execFileSync, spawnSync } from 'node:child_process';
import { chmodSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { delimiter, join } from 'node:path';

const read = (path) => readFileSync(new URL(`../../${path}`, import.meta.url), 'utf8');
const code = (yml) => yml.split('\n').filter((line) => !/^\s*#/.test(line)).join('\n');

// Ce qui sort du dépôt : une Release, un envoi à une boutique, un flux, un fichier poussé sur main.
const PUBLISHES = /gh release (create|upload|edit)|action-gh-release|altool --upload-app|msstore-submit|asc-testflight|asc-submit|asc-release-notes|actions\/push-main|desktop-dev-feed\.yml|sources\.yml/;
const GATE = 'uses: ./.github/actions/require-quality';

const jobs = new Map(
  code(read('workflows/desktop.yml')).split('\njobs:\n')[1].split(/\n(?= {2}[\w-]+:\n)/)
    .map((block) => [block.match(/^\s*([\w-]+):/)[1], block]),
);
const needs = (name) => (jobs.get(name).match(/^ {4}needs: \[?([^\]\n]+)/m)?.[1] ?? '').split(',').map((n) => n.trim()).filter(Boolean);

/**
 * Le job attend-il LUI-MÊME le vert avant de publier ? Par la garde, posée avant l'envoi ; ou par le job `quality-gate`,
 * nommé dans ses `needs` — et exigé en toutes lettres quand sa condition le ferait tourner malgré un `needs` en échec
 * (`!cancelled()`). Se dire gardé par un voisin ne compte pas : `linux` ne rejoue la garde qu'aux crans test et store.
 */
function guarded(name) {
  const block = jobs.get(name);
  const gate = block.indexOf(GATE);
  if (gate !== -1 && gate < block.search(PUBLISHES)) return true;
  if (!needs(name).includes('quality-gate')) return false;
  const loose = /!cancelled\(\)|always\(\)/.test(block);
  return !loose || /&& needs\['quality-gate'\]\.result == 'success'/.test(block);
}

test('desktop.yml : aucun job ne publie sans une qualité verte', () => {
  const publishing = [...jobs.keys()].filter((name) => name !== 'prepare' && PUBLISHES.test(jobs.get(name)));
  for (const expected of [
    'macos', 'mac-attach', 'mac-review', 'mac-floor', 'windows-store', 'windows-floor',
    'linux', 'manifest', 'release-feed', 'dev-feed-linux', 'dev-feed-testflight', 'sources',
  ]) {
    assert.ok(publishing.includes(expected), `${expected} n'est plus vu comme un job qui publie : la liste PUBLISHES est à revoir`);
  }
  for (const name of publishing) assert.ok(guarded(name), `${name} publie sans attendre la qualité`);
});

test('desktop.yml : un bump attend le vert AVANT de pousser son commit et son tag', () => {
  const block = jobs.get('prepare');
  assert.match(block, /mode: \$\{\{ inputs\.version == '' && github\.event_name == 'workflow_dispatch' && 'start' \|\| 'wait' \}\}/);
  assert.ok(block.indexOf(GATE) < block.indexOf('bump-version.mjs'));
});

// ── La garde elle-même, jouée avec un faux `gh` ──
function gate(mode, runs) {
  const dir = mkdtempSync(join(tmpdir(), 'gate-'));
  writeFileSync(join(dir, 'gh'), `#!/bin/sh\necho '${JSON.stringify(runs)}'\n`);
  chmodSync(join(dir, 'gh'), 0o755);
  const script = code(read('actions/require-quality/action.yml')).split('run: |\n')[1].replace(/^ {8}/gm, '');
  const env = { ...process.env, PATH: dir + delimiter + process.env.PATH, MODE: mode, WAIT_MINUTES: '0', REPO: 'x/y', SHA: 'a'.repeat(40) };
  try {
    // `--norc` : sur l'entrée que donne Node (une socket), bash se croit appelé par le réseau et relit `.bashrc`, qui refait le PATH.
    execFileSync('bash', ['--norc', '-c', script], { env, stdio: 'pipe', cwd: new URL('../../../', import.meta.url) });
    return true;
  } catch {
    return false;
  }
}
const run = (status, conclusion = null) => ({ status, conclusion });

// Le script lit les runs par `jq`, présent sur les machines de GitHub ; un poste peut ne pas l'avoir.
const jq = spawnSync('jq', ['--version']).status === 0;
test('require-quality : « start » laisse construire tant que rien n\'a échoué, « wait » exige le vert', { skip: !jq && 'jq absent' }, () => {
  const states = {
    green: [run('completed', 'success')],
    running: [run('in_progress')],
    absent: [],
    red: [run('completed', 'failure')],
    cancelled: [run('completed', 'cancelled')],
  };
  const passes = (mode) => Object.keys(states).filter((name) => gate(mode, states[name]));
  assert.deepEqual(passes('start'), ['green', 'running', 'absent']);
  assert.deepEqual(passes('wait'), ['green']);
  assert.equal(gate('zut', states.green), false);
});
