// Le CRAN DEV du bureau, côté flux (desktop.yml › `prepare` et `dev-feed`). Les règles sont
// pures et testées hors ligne (`lib/desktop-feed.mjs`, `lib/desktop-feed-dev.mjs`) ; ici, les
// seules lectures et écritures de fichiers. Rien n'est envoyé d'ici : c'est le workflow qui
// pose l'archive puis, EN DERNIER, le flux.
//
//   preflight  la clé qui signera est-elle une de celles que les apps compilent ? Écrit, pour
//              `$GITHUB_OUTPUT` : feed=<adresse du flux> channel=dev key_id=<la clé qui signera>
//                env : SIGNING_KEY, PUBLIC_KEYS, GITHUB_REPOSITORY
//   decide     le paquet construit + le flux en service → manifeste décidé, flux SIGNÉ
//                --appimage F --build-info F --version X.Y.Z --build N --sha S [--ref R]
//                [--previous F] [--key linux-x86_64-appimage] --out D        (mêmes env)
//              écrit D/dev.json, D/decided.json, D/<archive nommée par son build>, D/plan.json
//   review     ce que l'app relit (`tentacle-update-verify`) et ce qui est EN LIGNE = la décision ?
//                --decided F --read-back F --downloaded F [--key …]
//   prune      les anciens paquets à retirer : --build N, noms des assets sur l'entrée standard
import { createHash } from 'node:crypto';
import { copyFileSync, existsSync, mkdirSync, readFileSync, statSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { DEV_CHANNEL, deliveryManifest, reviewProblems } from './lib/desktop-feed.mjs';
import {
  DEV_FEED_ASSET, DEV_RELEASE_TAG, builtPackageProblems, devAssetName, devAssetUrl, devFeedUrl, devNotes,
  parsePublicKeys, prunableAssets, signingKey,
} from './lib/desktop-feed-dev.mjs';
import { openEnvelope, signEnvelope } from './lib/desktop-feed-sign.mjs';

const [command, ...args] = process.argv.slice(2);
const opt = {};
for (let i = 0; i < args.length; i++) {
  if (args[i].startsWith('--')) opt[args[i].slice(2)] = args[i + 1] && !args[i + 1].startsWith('--') ? args[++i] : '';
}
const env = process.env;
const key = opt.key || 'linux-x86_64-appimage';

function refuse(problems) {
  for (const problem of problems) console.log(`::error::${problem}`);
  process.exit(1);
}
const need = (name) => opt[name] || refuse([`option --${name} manquante`]);
const readJson = (file) => JSON.parse(readFileSync(file, 'utf8'));
const digest = (file) => ({ sha256: createHash('sha256').update(readFileSync(file)).digest('hex'), size: statSync(file).size });
const signing = () => signingKey({ privatePem: env.SIGNING_KEY, publicKeys: env.PUBLIC_KEYS });

if (command === 'preflight') {
  const { keyId, problems } = signing();
  if (problems.length) refuse(problems.map((problem) => `cran dev (Linux) : ${problem}. Gestes : apps/desktop/packaging/MISE-A-JOUR.md, « La clé ».`));
  console.log(`feed=${devFeedUrl(env.GITHUB_REPOSITORY)}`);
  console.log(`channel=${DEV_CHANNEL}`);
  console.log(`key_id=${keyId}`);
} else if (command === 'decide') {
  const [version, build, out] = [need('version'), Number(need('build')), need('out')];
  const { keyId, problems: keyProblems } = signing();
  if (keyProblems.length) refuse(keyProblems);
  const appimage = need('appimage');
  const info = existsSync(need('build-info')) ? readJson(opt['build-info']) : null;
  const built = builtPackageProblems({ info, build });
  if (built.length) refuse(built);
  // Le flux EN SERVICE, relu par sa signature : une première fois, il n'y en a pas.
  let previous = null;
  if (opt.previous && existsSync(opt.previous)) {
    const opened = openEnvelope(readFileSync(opt.previous, 'utf8'), parsePublicKeys(env.PUBLIC_KEYS));
    if (!opened.ok) {
      refuse([`le flux dev en service ne s'ouvre pas (${opened.code}) : rien n'est publié par-dessus. Après une rotation de clé, retire l'asset ${DEV_FEED_ASSET} de la Release ${DEV_RELEASE_TAG} à la main.`]);
    }
    previous = opened.manifest;
  }
  const name = devAssetName({ version, build, key });
  const repo = env.GITHUB_REPOSITORY;
  const { problems, manifest } = deliveryManifest({
    version, build, channel: DEV_CHANNEL, level: 'normal', previous,
    targets: [key], assets: { [key]: { url: devAssetUrl(repo, name), ...digest(appimage) } },
    notes: devNotes({ version, build, sha: need('sha'), ref: opt.ref }),
    downloadUrl: `https://github.com/${repo}/releases/tag/${DEV_RELEASE_TAG}`,
    now: Math.floor(Date.now() / 1000),
  });
  if (problems.length) refuse(problems);
  mkdirSync(out, { recursive: true });
  copyFileSync(appimage, join(out, name));
  writeFileSync(join(out, 'decided.json'), `${JSON.stringify(manifest, null, 2)}\n`);
  writeFileSync(join(out, DEV_FEED_ASSET), signEnvelope(manifest, env.SIGNING_KEY, keyId));
  // Ce que le workflow lit ensuite : le nom de l'archive, et le build qu'une app en service porte
  // (celui d'avant : la règle de l'app doit lui PROPOSER celui-ci).
  const plan = {
    asset: name, url: manifest.assets[key].url, release: `${version}+${build}`,
    previousVersion: previous?.version ?? version, previousBuild: previous?.build ?? build - 1,
  };
  writeFileSync(join(out, 'plan.json'), `${JSON.stringify(plan)}\n`);
  console.log(`Flux dev décidé : ${version} build ${build} (avant : ${previous ? `${previous.version} build ${previous.build}` : 'aucun'}) — ${name}`);
} else if (command === 'review') {
  const decided = readJson(need('decided'));
  const readBack = readJson(need('read-back'));
  const problems = reviewProblems({ decided, readBack, downloads: { [key]: digest(need('downloaded')) } });
  // La règle de l'app, jouée pour un appareil au build d'avant : il doit se voir PROPOSER ce build.
  const wanted = `${decided.version}+${decided.build}`;
  const { prompt, release } = readBack.verdict ?? {};
  if (prompt !== 'propose' || release !== wanted) {
    problems.push(`une app au build d'avant ne prendrait pas ce paquet : la règle rend « ${prompt ?? ''} » pour « ${release ?? ''} », « propose » pour « ${wanted} » était attendu`);
  }
  if (problems.length) refuse(problems);
  console.log(`Flux dev relu par le code de l'app et archive en ligne conformes : ${wanted}.`);
} else if (command === 'prune') {
  const names = readFileSync(0, 'utf8').split('\n').map((line) => line.trim()).filter(Boolean);
  for (const name of prunableAssets(names, Number(need('build')))) console.log(name);
} else {
  console.error('usage : desktop-feed-dev.mjs preflight | decide | review | prune (voir l\'en-tête)');
  process.exit(64);
}
