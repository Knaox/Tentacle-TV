// Le CRAN DEV du bureau, côté flux (desktop.yml › `prepare`, et desktop-dev-feed.yml). Les règles sont
// pures et testées hors ligne (`lib/desktop-feed.mjs`, `lib/desktop-feed-dev.mjs`) ; ici, les
// seules lectures et écritures de fichiers. Rien n'est envoyé d'ici : c'est le workflow qui
// pose l'archive puis, EN DERNIER, le flux.
//
//   preflight  la clé qui signera est-elle une de celles que les apps compilent ? Écrit, pour
//              `$GITHUB_OUTPUT` : feed=<adresse du flux> channel=dev key_id=<la clé qui signera>
//                env : SIGNING_KEY, PUBLIC_KEYS, GITHUB_REPOSITORY
//   decide     ce que CE run livre + le flux en service → manifeste décidé, flux SIGNÉ
//                --version X.Y.Z --build N --sha S [--ref R] [--previous F] --out D
//                [--appimage F --build-info F [--key linux-x86_64-appimage]]   Linux livré
//                [--testflight]                       macOS : build traité ET distribué sur TestFlight
//                [--mandatory]                        L-15 : ce build est OBLIGATOIRE (plancher des builds)
//              écrit D/dev.json, D/decided.json, D/plan.json (et D/<archive nommée par son build>)
//   built      le paquet construit porte-t-il ce build et le canal dev ? --build-info F --build N
//   review     ce que l'app relit (`tentacle-update-verify`) et ce qui est EN LIGNE = la décision ?
//                --decided F --plan F [--read-back F] [--read-back-testflight F] [--downloaded F]
//   prune      les anciens paquets à retirer : --build N, noms des assets sur l'entrée standard
import { createHash } from 'node:crypto';
import { copyFileSync, existsSync, mkdirSync, readFileSync, statSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { DEV_CHANNEL, reviewProblems } from './lib/desktop-feed.mjs';
import {
  DEV_FEED_ASSET, DEV_RELEASE_TAG, TESTFLIGHT_STORE, builtPackageProblems, devAssetName, devAssetUrl, devFeedManifest,
  devFeedUrl, devNotes, parsePublicKeys, prunableAssets, signingKey,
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
  if (problems.length) refuse(problems.map((problem) => `cran dev : ${problem}. Gestes : apps/desktop/packaging/MISE-A-JOUR.md, « La clé ».`));
  console.log(`feed=${devFeedUrl(env.GITHUB_REPOSITORY)}`);
  console.log(`channel=${DEV_CHANNEL}`);
  console.log(`key_id=${keyId}`);
} else if (command === 'decide') {
  const [version, build, out] = [need('version'), Number(need('build')), need('out')];
  const { keyId, problems: keyProblems } = signing();
  if (keyProblems.length) refuse(keyProblems);
  // Linux livré par ce run : son AppImage ; macOS livré : `--testflight` (build traité ET distribué).
  const appimage = opt.appimage || null;
  const testflight = 'testflight' in opt;
  const mandatory = 'mandatory' in opt;
  if (appimage) {
    const info = existsSync(need('build-info')) ? readJson(opt['build-info']) : null;
    const built = builtPackageProblems({ info, build });
    if (built.length) refuse(built);
  }
  // Le flux EN SERVICE, relu par sa signature : une première fois, il n'y en a pas.
  let previous = null;
  if (opt.previous && existsSync(opt.previous)) {
    const opened = openEnvelope(readFileSync(opt.previous, 'utf8'), parsePublicKeys(env.PUBLIC_KEYS));
    if (!opened.ok) {
      refuse([`le flux dev en service ne s'ouvre pas (${opened.code}) : rien n'est publié par-dessus. Après une rotation de clé, retire l'asset ${DEV_FEED_ASSET} de la Release ${DEV_RELEASE_TAG} à la main.`]);
    }
    previous = opened.manifest;
  }
  const repo = env.GITHUB_REPOSITORY;
  const name = appimage ? devAssetName({ version, build, key }) : null;
  const { problems, manifest } = devFeedManifest({
    previous, version, build, testflight, mandatory,
    assets: appimage ? { [key]: { url: devAssetUrl(repo, name), ...digest(appimage) } } : null,
    notes: devNotes({ version, build, sha: need('sha'), ref: opt.ref }),
    downloadUrl: `https://github.com/${repo}/releases/tag/${DEV_RELEASE_TAG}`,
    now: Math.floor(Date.now() / 1000),
  });
  if (problems.length) refuse(problems);
  mkdirSync(out, { recursive: true });
  if (appimage) copyFileSync(appimage, join(out, name));
  writeFileSync(join(out, 'decided.json'), `${JSON.stringify(manifest, null, 2)}\n`);
  writeFileSync(join(out, DEV_FEED_ASSET), signEnvelope(manifest, env.SIGNING_KEY, keyId));
  // Ce que le workflow lit ensuite : l'archive posée par CE run, celle du flux à retélécharger, et
  // ce qu'une app en service porte (celle d'avant : la règle de l'app doit lui PROPOSER ce run).
  // La relance du build en service n'a pas de build d'avant dans le flux : celui qui le précède.
  const served = previous?.stores?.[TESTFLIGHT_STORE];
  const again = previous?.build === build;
  const plan = {
    asset: name, url: manifest.assets?.[key]?.url ?? null, release: `${version}+${build}`, mandatory,
    previousVersion: previous?.version ?? version, previousBuild: previous?.build < build ? previous.build : build - 1,
    testflight: testflight ? { previousVersion: served?.version ?? version, previousBuild: served?.build ?? build - 1 } : null,
  };
  writeFileSync(join(out, 'plan.json'), `${JSON.stringify(plan)}\n`);
  const said = [appimage && `Linux ${name}`, testflight && `TestFlight build ${build}`].filter(Boolean).join(' + ');
  const level = mandatory ? 'OBLIGATOIRE' : 'normal';
  const before = previous ? `${previous.version} build ${previous.build ?? '—'}${again ? ', relancé : le flux est complété' : ''}` : 'aucun';
  console.log(`Flux dev décidé : ${version} build ${build}, ${level} (avant : ${before}) — ${said}`);
} else if (command === 'built') {
  // Le paquet construit par CE run porte-t-il ce build et le canal dev ? (macOS : avant l'envoi à Apple.)
  const info = existsSync(need('build-info')) ? readJson(opt['build-info']) : null;
  const problems = builtPackageProblems({ info, build: Number(need('build')) });
  if (problems.length) refuse(problems);
  console.log(`Paquet du canal dev, build ${info.build} : il recevra le suivant.`);
} else if (command === 'review') {
  const decided = readJson(need('decided'));
  const plan = readJson(need('plan'));
  const backs = [opt['read-back'], opt['read-back-testflight']].filter(Boolean).map(readJson);
  if (!backs.length) refuse(['aucune relecture du flux par le code de l\'app']);
  const downloads = opt.downloaded ? { [key]: digest(opt.downloaded) } : {};
  const problems = backs.flatMap((readBack) => reviewProblems({ decided, readBack, downloads }));
  // La règle de l'app, jouée pour un appareil au build d'avant : il doit se voir PROPOSER ce run —
  // ou, build obligatoire, le recevoir par l'écran plein (Linux : installer ; TestFlight : l'ouvrir).
  const wanted = plan.release;
  const expected = plan.mandatory ? 'block' : 'propose';
  const verdictOf = (file, label, extra) => {
    if (!file) return problems.push(`${label} : la relecture manque`);
    const { prompt, release, action, stableExit } = readJson(file).verdict ?? {};
    const button = extra ? action === 'openStore' && (plan.mandatory || stableExit === true) : !plan.mandatory || action === 'install';
    if (prompt !== expected || release !== wanted || !button) {
      problems.push(`${label} : une app au build d'avant ne prendrait pas ce paquet — la règle rend « ${prompt ?? ''} » pour « ${release ?? ''} » (bouton ${action ?? ''}, retour à l'App Store ${stableExit ?? ''}), « ${expected} » pour « ${wanted} » était attendu`);
    }
  };
  if (plan.asset) verdictOf(opt['read-back'], 'Linux', false);
  if (plan.testflight) verdictOf(opt['read-back-testflight'], 'TestFlight', true);
  if (problems.length) refuse(problems);
  console.log(`Flux dev relu par le code de l'app et archive en ligne conformes : ${wanted} (${expected}).`);
} else if (command === 'prune') {
  const names = readFileSync(0, 'utf8').split('\n').map((line) => line.trim()).filter(Boolean);
  for (const name of prunableAssets(names, Number(need('build')))) console.log(name);
} else {
  console.error('usage : desktop-feed-dev.mjs preflight | decide | built | review | prune (voir l\'en-tête)');
  process.exit(64);
}
