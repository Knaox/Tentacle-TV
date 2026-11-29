// Le pré-vol de la REPRISE du bureau (H-11), appelé par `prepare` de desktop.yml pour chaque cible
// que le plan reprend (`promote`) : le binaire testé porte-t-il la connexion directe à Jellyfin
// demandée ? Sinon, ou s'il ne le dit pas : REFUS (code 1) avant le moindre job — jamais un binaire
// livré avec une autre valeur que celle choisie. La règle : lib/desktop-build-info.mjs.
//
//   node desktop-direct-probe.mjs linux   — env TAG (la Release reprise)
//   node desktop-direct-probe.mjs macos   — env ASC_KEY_ID, ASC_ISSUER, ASC_KEY_P8, BUNDLE_ID :
//                                           le DERNIER build TestFlight traité de la version (celui
//                                           que asc-submit-review.mjs rattache), son artefact
//   Toujours : VERSION, WANTED (true|false), GH_TOKEN, GITHUB_REPOSITORY.
//
// LECTURE SEULE (gh, App Store Connect).
import { execFileSync } from 'node:child_process';
import { mkdtempSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { createAscClient, findApp, findLatestTestedBuild } from './lib/asc-api.mjs';
import {
  buildInfoArtifactName, parseBuildInfo, parseJellyfinDirectInput, promoteDirectVerdict,
} from './lib/desktop-build-info.mjs';

const target = process.argv[2];
const { VERSION, WANTED, GITHUB_REPOSITORY } = process.env;

const gh = (args, encoding = 'utf8') => execFileSync('gh', args, { encoding, stdio: ['ignore', 'pipe', 'pipe'] });

/** La Release Linux reprise garde `build-info.json` en pièce jointe. */
function linuxRecorded() {
  const { TAG } = process.env;
  const source = `pièce jointe build-info.json de la Release ${TAG}`;
  try {
    return { recorded: parseBuildInfo(gh(['release', 'download', TAG, '--pattern', 'build-info.json', '--output', '-'])), source };
  } catch {
    return { recorded: null, source };
  }
}

/** Le dernier build TestFlight de la version, puis l'artefact que son run a laissé. */
async function macosRecorded() {
  const { ASC_KEY_ID, ASC_ISSUER, ASC_KEY_P8, BUNDLE_ID } = process.env;
  const api = createAscClient({ keyId: ASC_KEY_ID, issuer: ASC_ISSUER, p8: ASC_KEY_P8 });
  const app = await findApp(api, BUNDLE_ID);
  const tested = await findLatestTestedBuild(api, app.id, { version: VERSION, platform: 'MAC_OS' });
  const build = tested?.attributes?.version;
  if (!build) return { recorded: null, source: 'aucun build TestFlight traité pour cette version' };
  const name = buildInfoArtifactName('macos', VERSION, build);
  const source = `artefact ${name} (build TestFlight ${build}, gardé 90 jours)`;
  try {
    const listed = JSON.parse(gh(['api', `repos/${GITHUB_REPOSITORY}/actions/artifacts?name=${name}&per_page=10`]));
    const artifact = (listed.artifacts ?? []).find((a) => !a.expired);
    if (!artifact) return { recorded: null, source };
    const zip = join(mkdtempSync(join(tmpdir(), 'build-info-')), 'a.zip');
    writeFileSync(zip, gh(['api', `repos/${GITHUB_REPOSITORY}/actions/artifacts/${artifact.id}/zip`], 'buffer'));
    const text = execFileSync('unzip', ['-p', zip, 'build-info.json'], { encoding: 'utf8' });
    return { recorded: parseBuildInfo(text), source };
  } catch {
    return { recorded: null, source };
  }
}

const probes = { linux: linuxRecorded, macos: macosRecorded };
const labels = { linux: 'Linux', macos: 'macOS' };
if (!probes[target] || !VERSION) {
  console.error('usage : VERSION=X.Y.Z WANTED=true|false node desktop-direct-probe.mjs linux|macos');
  process.exit(2);
}

try {
  const wanted = parseJellyfinDirectInput(WANTED);
  const { recorded, source } = await probes[target]();
  const verdict = promoteDirectVerdict({ label: labels[target], version: VERSION, wanted, recorded, source });
  if (!verdict.ok) {
    console.error(`::error::${verdict.reason}`);
    process.exit(1);
  }
  console.error(`::notice::${verdict.reason}`);
} catch (e) {
  console.error(`::error::${labels[target]} ${VERSION} : impossible de vérifier la connexion directe du binaire testé (${e.message}) — reprise refusée.`);
  process.exit(1);
}
