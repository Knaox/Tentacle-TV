#!/usr/bin/env node
// L'obligatoire d'une livraison du bureau (règle : lib/store-floor.mjs), joué par desktop.yml :
//
//   node .github/scripts/store-floor.mjs guard --channel store --targets windows
//       dans `prepare`, AVANT le bump : refuse un « mandatory » qui ne dirait rien ; écrit, pour
//       GITHUB_OUTPUT, qui reçoit son plancher au cran store (`windows=`, `macos=`, `linux=`).
//   node .github/scripts/store-floor.mjs raise --version X.Y.Z [--block B] [--file updates/store-versions.json]
//       jobs `windows-floor` et `mac-floor`, après la soumission acceptée : pose `<bloc>.minVersion`
//       (`microsoftStore` d'office, ou `macAppStore`).
import { readFileSync, writeFileSync } from 'node:fs';
import { WINDOWS_BLOCK, mandatoryScope, raiseFloor } from './lib/store-floor.mjs';

const [command, ...args] = process.argv.slice(2);
const opt = {};
for (let i = 0; i < args.length; i++) {
  if (args[i].startsWith('--')) opt[args[i].slice(2)] = args[i + 1] && !args[i + 1].startsWith('--') ? args[++i] : '';
}

if (command === 'guard') {
  const scope = mandatoryScope({ channel: opt.channel, targets: opt.targets });
  if (scope.refusal) {
    console.error(`::error::${scope.refusal}`);
    process.exit(1);
  }
  for (const system of ['windows', 'macos', 'linux']) console.log(`${system}=${scope[system]}`);
} else if (command === 'raise') {
  const file = opt.file || 'updates/store-versions.json';
  const block = opt.block || WINDOWS_BLOCK;
  try {
    const { manifest, before, after, changed } = raiseFloor(JSON.parse(readFileSync(file, 'utf8')), opt.version, block);
    writeFileSync(file, `${JSON.stringify(manifest, null, 2)}\n`);
    console.log(
      changed
        ? `${block}.minVersion : ${before ?? '(aucun)'} → ${after}`
        : `${block}.minVersion reste ${after} (jamais baissé)`,
    );
  } catch (error) {
    console.error(`::error::plancher de ${block} impossible : ${error.message}`);
    process.exit(1);
  }
} else {
  console.error('usage : store-floor.mjs guard --channel C --targets T | raise --version X.Y.Z [--block B] [--file F]');
  process.exit(2);
}
