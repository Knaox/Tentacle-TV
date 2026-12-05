// Le FLUX LOCAL du banc des mises à jour (Linux) : la clé de TEST, et un flux `dev` signé servi
// en boucle locale. La clé de test n'est acceptée par l'app que face à un flux `http://127.0.0.1…`,
// et un tel flux n'accepte qu'elle (`tentacle-gpui-shell` `update/feed.rs`) — jamais un paquet livré.
//
//   node feed.mjs key <dossier>          crée <dossier>/test.pem s'il manque ; écrit « test:<base64> »
//   node feed.mjs publish --pem F --www D --base http://127.0.0.1:PORT --version X.Y.Z --build N
//                         --appimage F [--corrupt] [--level mandatory]
//
// `publish` passe par la DÉCISION DE LA CI (`deliveryManifest`, canal dev) : un build qui ne monte
// pas par rapport au flux déjà servi est refusé ici comme il le serait dans desktop.yml (code 1).
// Seule l'adresse de l'archive est remplacée après coup par celle de la boucle locale, que la
// décision — faite pour des adresses https — refuserait. `--corrupt` : l'archive SERVIE a deux
// octets retournés (même taille), le flux gardant l'empreinte de la vraie.
import { createHash, generateKeyPairSync } from 'node:crypto';
import { constants, copyFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { deliveryManifest } from '../../../../.github/scripts/lib/desktop-feed.mjs';
import { DEV_FEED_ASSET, devAssetName, devNotes } from '../../../../.github/scripts/lib/desktop-feed-dev.mjs';
import { openEnvelope, publicKeyOf, signEnvelope } from '../../../../.github/scripts/lib/desktop-feed-sign.mjs';

const [command, ...args] = process.argv.slice(2);
const opt = {};
for (let i = 0; i < args.length; i++) {
  if (args[i].startsWith('--')) opt[args[i].slice(2)] = args[i + 1] && !args[i + 1].startsWith('--') ? args[++i] : true;
}
const KEY_ID = 'test';
const TARGET = 'linux-x86_64-appimage';

if (command === 'key') {
  const dir = args[0];
  const file = join(dir, 'test.pem');
  if (!existsSync(file)) {
    mkdirSync(dir, { recursive: true });
    const pem = generateKeyPairSync('ed25519').privateKey.export({ type: 'pkcs8', format: 'pem' });
    writeFileSync(file, pem, { mode: 0o600 });
  }
  console.log(`${KEY_ID}:${publicKeyOf(readFileSync(file, 'utf8'))}`);
} else if (command === 'publish') {
  const pem = readFileSync(opt.pem, 'utf8');
  const [version, build] = [opt.version, Number(opt.build)];
  const bytes = readFileSync(opt.appimage);
  const name = devAssetName({ version, build, key: TARGET });
  const feed = join(opt.www, DEV_FEED_ASSET);
  let previous = null;
  if (existsSync(feed)) {
    const opened = openEnvelope(readFileSync(feed, 'utf8'), { [KEY_ID]: publicKeyOf(pem) });
    if (!opened.ok) throw new Error(`flux déjà servi illisible : ${opened.code}`);
    previous = opened.manifest;
  }
  const { problems, manifest } = deliveryManifest({
    version, build, channel: 'dev', level: opt.level || 'normal', previous, targets: [TARGET],
    assets: { [TARGET]: { url: `https://bench.invalid/${name}`, sha256: createHash('sha256').update(bytes).digest('hex'), size: bytes.length } },
    notes: devNotes({ version, build, sha: 'banc0000', ref: 'banc local' }),
    // Une obligatoire porte sa raison, dans les deux langues (la décision de la CI l'exige).
    ...(opt.level === 'mandatory'
      ? { reason: { fr: 'Banc : mise à jour obligatoire.', en: 'Bench: mandatory update.' } }
      : {}),
    now: Math.floor(Date.now() / 1000),
  });
  if (problems.length) {
    for (const problem of problems) console.log(`refus de la décision : ${problem}`);
    process.exit(1);
  }
  manifest.assets[TARGET].url = `${opt.base}/${name}`;
  if (opt.corrupt) {
    const middle = Math.floor(bytes.length / 2);
    bytes[middle] ^= 0xff;
    bytes[middle + 1] ^= 0xff;
  }
  mkdirSync(opt.www, { recursive: true });
  // Intacte : un clone (gratuit sur btrfs) ; corrompue : ses octets retouchés.
  if (opt.corrupt) writeFileSync(join(opt.www, name), bytes);
  else copyFileSync(opt.appimage, join(opt.www, name), constants.COPYFILE_FICLONE);
  // Le flux EN DERNIER, comme dans la CI.
  writeFileSync(feed, signEnvelope(manifest, pem, KEY_ID));
  console.log(`flux local : ${version} build ${build} → ${name}${opt.corrupt ? ' (archive servie CORROMPUE)' : ''}`);
} else {
  console.error('usage : feed.mjs key <dossier> | publish … (voir l\'en-tête)');
  process.exit(64);
}
