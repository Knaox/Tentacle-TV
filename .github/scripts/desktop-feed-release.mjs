// Le flux de LIVRAISON du bureau sous Linux (desktop.yml, crans test et store : `prepare` et
// `release-feed`). Les règles sont pures et testées hors ligne (`lib/desktop-feed.mjs`,
// `lib/desktop-feed-release.mjs`) ; ici, les seules lectures et écritures de fichiers. Rien n'est
// envoyé d'ici : le workflow retélécharge les archives puis, EN DERNIER, pousse le flux sur `main`.
//
//   preflight  la clé qui signera est-elle une de celles que les apps compilent ? La décision jouée
//              À BLANC contre le flux en service (`--previous`, sinon `updates/desktop/<canal>.json`
//              du commit figé). Écrit, pour `$GITHUB_OUTPUT` :
//              feed=<adresse compilée> channel=<beta|stable> key_id=<la clé qui signera>
//                --cran test|store --version X.Y.Z [--mandatory] [--previous F]
//                env : SIGNING_KEY, PUBLIC_KEYS
//   decide     les archives de la Release + le flux en service → manifeste décidé, flux SIGNÉ
//                --cran test|store --version X.Y.Z --tag T --sums F --listing F --build-info F
//                --changelog F --out D --previous F   (le flux relu de `main` ; absent : premier flux)
//                [--mandatory]   cran store : plancher à cette version, tout appareil plus ancien bloque
//                [--feed beta]   cran store : le flux bêta, qui suit la stable (mêmes archives)
//                env : SIGNING_KEY, PUBLIC_KEYS, GITHUB_REPOSITORY
//              écrit D/<canal>.json, D/decided.json, D/plan.json, et publish=<true|false> dans
//              `$GITHUB_OUTPUT` (false : la bêta en service est en avance, rien n'est écrit)
//   review     ce que l'app relit (`tentacle-update-verify`, une relecture par archive) et ce qui
//              est EN LIGNE (archives retéléchargées) = la décision ?
//                --decided F --plan F --read-back D --downloaded D   (fichiers nommés par clé)
import { createHash } from 'node:crypto';
import { appendFileSync, existsSync, mkdirSync, readFileSync, statSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { extractSection, toPlainText, truncateAtBullet } from './lib/changelog.mjs';
import { deliveryManifest, releaseLabel, reviewProblems } from './lib/desktop-feed.mjs';
import { parsePublicKeys, signingKey } from './lib/desktop-feed-dev.mjs';
import {
  betaAhead, builtForChannel, mandatoryDecision, parseDefaults, readBackDevice, releaseAssets, releaseChannel, releaseFeed,
  releaseFeedFile, releaseFeedUrl, releasePageUrl, verdictProblems,
} from './lib/desktop-feed-release.mjs';
import { openEnvelope, signEnvelope } from './lib/desktop-feed-sign.mjs';

const [command, ...args] = process.argv.slice(2);
const opt = {};
for (let i = 0; i < args.length; i++) {
  if (args[i].startsWith('--')) opt[args[i].slice(2)] = args[i + 1] && !args[i + 1].startsWith('--') ? args[++i] : '';
}
const env = process.env;
const DEFAULTS = 'apps/desktop/packaging/update-defaults.env';
// Les notes du flux : celles de la Release (bloc nu du changelog), en texte, à la longueur du Store.
const NOTES_MAX = 1500;

function refuse(problems) {
  for (const problem of problems) console.log(`::error::${problem}`);
  process.exit(1);
}
const need = (name) => opt[name] || refuse([`option --${name} manquante`]);
const readJson = (file) => JSON.parse(readFileSync(file, 'utf8'));
const digest = (file) => ({ sha256: createHash('sha256').update(readFileSync(file)).digest('hex'), size: statSync(file).size });
const orRefuse = (decide) => {
  try {
    return decide();
  } catch (error) {
    return refuse([error.message]);
  }
};
const channelOf = () => orRefuse(() => releaseChannel(need('cran')));
/** Dit au workflow s'il y a un flux à publier (hors CI : rien à écrire). */
const publishes = (yes) => { if (env.GITHUB_OUTPUT) appendFileSync(env.GITHUB_OUTPUT, `publish=${yes}\n`); };
const signing = () => signingKey({ privatePem: env.SIGNING_KEY, publicKeys: env.PUBLIC_KEYS });

/** Le flux EN SERVICE, relu par sa signature ; absent : la première publication de ce canal. */
function previousOf(channel, file) {
  if (!existsSync(file)) return null;
  const opened = openEnvelope(readFileSync(file, 'utf8'), parsePublicKeys(env.PUBLIC_KEYS));
  if (!opened.ok) {
    refuse([`le flux ${channel} en service ne s'ouvre pas (${opened.code}) : rien n'est publié par-dessus. Après une rotation de clé, l'ancienne clé publique doit rester dans TENTACLE_UPDATE_PUBLIC_KEYS.`]);
  }
  return opened.manifest;
}

if (command === 'preflight') {
  const channel = channelOf();
  const version = need('version');
  const { keyId, problems } = signing();
  if (problems.length) refuse(problems.map((problem) => `flux ${channel} : ${problem}. Gestes : apps/desktop/packaging/MISE-A-JOUR.md, « La clé ».`));
  let feed;
  try {
    feed = releaseFeedUrl(parseDefaults(readFileSync(DEFAULTS, 'utf8')).TENTACLE_UPDATE_FEED_BASE, channel);
  } catch (error) {
    refuse([`${DEFAULTS} : ${error.message}`]);
  }
  // À BLANC, avec une archive fictive : version qui recule, canal qui change, plancher en service
  // illisible arrêtent le run avant le moindre build.
  // Sans `--previous` : le fichier du dépôt, au commit figé.
  const served = previousOf(channel, opt.previous || releaseFeedFile(channel));
  const { problems: dry } = deliveryManifest({
    // Un build fictif au-dessus de celui en service (le bêta le compte ; le vrai vient du paquet).
    version, channel, level: 'normal', build: (served?.build ?? 0) + 1,
    previous: served, targets: ['linux-x86_64-appimage'], ...mandatoryDecision('mandatory' in opt, version),
    assets: { 'linux-x86_64-appimage': { url: 'https://example.invalid/a', sha256: '0'.repeat(64), size: 1 } },
    notes: { fr: '', en: '' }, now: Math.floor(Date.now() / 1000),
  });
  if (dry.length) refuse(dry.map((problem) => `flux ${channel} (décision à blanc) : ${problem}`));
  console.log(`feed=${feed}`);
  console.log(`channel=${channel}`);
  console.log(`key_id=${keyId}`);
} else if (command === 'decide') {
  // Le canal que le paquet COMPILE, et le flux publié : le même, sauf la bêta qui suit la stable.
  const compiled = channelOf();
  const channel = orRefuse(() => releaseFeed(opt.cran, opt.feed));
  const [version, tag, out] = [need('version'), need('tag'), need('out')];
  const { keyId, problems: keyProblems } = signing();
  if (keyProblems.length) refuse(keyProblems);
  const info = existsSync(need('build-info')) ? readJson(opt['build-info']) : null;
  const built = builtForChannel({ info, channel: compiled, version });
  if (built.length) refuse(built);
  const repo = env.GITHUB_REPOSITORY;
  const { assets, problems: assetProblems } = releaseAssets({
    sums: readFileSync(need('sums'), 'utf8'), listing: readJson(need('listing')).assets ?? [], repo, tag, version,
  });
  if (assetProblems.length) refuse(assetProblems);
  const section = extractSection(readFileSync(need('changelog'), 'utf8'), { version });
  if (!section) refuse([`aucun bloc « ## [${version}] » dans ${opt.changelog} : le flux n'aurait pas de notes`]);
  const plain = (md) => truncateAtBullet(toPlainText(md ?? ''), NOTES_MAX);
  // Toujours celui de `main` (relu par le workflow) : un fichier absent est le premier flux du canal.
  const previous = previousOf(channel, need('previous'));
  if (channel !== compiled && betaAhead({ served: previous, version, build: info?.build })) {
    console.log(`::notice::Flux ${channel} : ${releaseLabel(previous)} est en avance sur ${version}+${info?.build ?? '?'}, il reste en service.`);
    publishes(false);
    process.exit(0);
  }
  // Le build que le paquet a COMPILÉ (celui que l'app compare) : écrit au flux là où il compte (bêta).
  const { problems, manifest } = deliveryManifest({
    version, channel, level: 'normal', build: info?.build, previous, targets: Object.keys(assets),
    ...mandatoryDecision('mandatory' in opt, version),
    assets: Object.fromEntries(Object.entries(assets).map(([key, { url, sha256, size }]) => [key, { url, sha256, size }])),
    notes: { fr: plain(section.fr), en: plain(section.en) },
    notesUrl: releasePageUrl(repo, tag), downloadUrl: releasePageUrl(repo, tag),
    now: Math.floor(Date.now() / 1000),
  });
  if (problems.length) refuse(problems);
  mkdirSync(out, { recursive: true });
  writeFileSync(join(out, 'decided.json'), `${JSON.stringify(manifest, null, 2)}\n`);
  writeFileSync(join(out, `${channel}.json`), signEnvelope(manifest, env.SIGNING_KEY, keyId));
  const device = readBackDevice({ decided: manifest, previous });
  const plan = { channel, file: releaseFeedFile(channel), keys: Object.keys(manifest.assets), ...device };
  writeFileSync(join(out, 'plan.json'), `${JSON.stringify(plan)}\n`);
  publishes(true);
  const before = previous ? `${previous.version}${previous.build ? `+${previous.build}` : ''}` : 'aucun';
  console.log(`Flux ${channel} décidé : ${version}, ${'mandatory' in opt ? 'OBLIGATOIRE' : 'normal'} (avant : ${before}) — ${plan.keys.join(', ')} ; règle jouée depuis ${device.current} : « ${device.expected} ».`);
} else if (command === 'review') {
  const decided = readJson(need('decided'));
  const plan = readJson(need('plan'));
  const [backs, fetched] = [need('read-back'), need('downloaded')];
  const readBacks = {};
  const downloads = {};
  for (const key of plan.keys) {
    if (existsSync(join(backs, `${key}.json`))) readBacks[key] = readJson(join(backs, `${key}.json`));
    if (existsSync(join(fetched, key))) downloads[key] = digest(join(fetched, key));
  }
  const first = readBacks[plan.keys[0]];
  if (!first) refuse(['aucune relecture du flux par le code de l\'app']);
  // Le manifeste relu est le même pour chaque archive : une relecture suffit à le comparer.
  const problems = [...reviewProblems({ decided, readBack: first, downloads }), ...verdictProblems({ decided, plan, readBacks })];
  if (problems.length) refuse(problems);
  console.log(`Flux ${plan.channel} relu par le code de l'app et archives en ligne conformes : ${decided.version} (${plan.expected} depuis ${plan.current}) — ${plan.keys.join(', ')}.`);
} else {
  console.error('usage : desktop-feed-release.mjs preflight | decide | review (voir l\'en-tête)');
  process.exit(64);
}
