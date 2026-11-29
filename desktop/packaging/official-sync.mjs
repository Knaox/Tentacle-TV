#!/usr/bin/env node
// Recopie le bureau GPUI (et le moteur qu'il emploie) d'un COMMIT du clone du chantier
// (`Tentacle-Coeur`) dans un worktree du dépôt officiel (`Tentacle-TV`) — rejouable à chaque tête :
//
//   node desktop/packaging/official-sync.mjs --from <clone> --rev <sha> --to <worktree Tentacle-TV>
//
// 1. refuse des changements non commités dans un chemin GÉRÉ de la cible, ou un `--rev` qui
//    n'est pas un commit du clone (le reste de la cible peut être en cours de travail) ;
// 2. chemins recopiés (`MIRRORED`) : retire leurs fichiers SUIVIS dans la cible (jamais un fichier
//    ignoré ni un dossier entier), puis `git archive <rev> | tar -x` ;
// 3. dérive `Cargo.toml` et `Cargo.lock` racine (`official-sync-lib.mjs`) et VÉRIFIE que le verrou
//    élagué n'ajoute ni ne monte rien ;
// 4. les dates : seul ce qui a CHANGÉ prend l'heure actuelle, le reste garde la sienne (`mtimePlan`) ;
// 5. `git add` de ce qu'il gère, et le résumé. Il ne commite PAS : c'est un geste à part, relu.
import { execFileSync, spawnSync } from 'node:child_process';
import { existsSync, readFileSync, readdirSync, rmSync, rmdirSync, statSync, utimesSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { DERIVED, MIRRORED, deriveRootManifest, dirMtimePlan, lockNames, lockSubsetProblems, mtimePlan } from './official-sync-lib.mjs';

function args() {
  const out = {};
  const argv = process.argv.slice(2);
  for (let i = 0; i < argv.length; i += 1) {
    const m = /^--(from|rev|to)$/.exec(argv[i]);
    if (!m) fail(`argument inconnu : ${argv[i]} (attendus : --from <clone> --rev <sha> --to <worktree>)`);
    out[m[1]] = argv[(i += 1)];
  }
  for (const k of ['from', 'rev', 'to']) if (!out[k]) fail(`--${k} manquant`);
  return { from: resolve(out.from), rev: out.rev, to: resolve(out.to) };
}

function fail(message) {
  console.error(`official-sync : ${message}`);
  process.exit(1);
}

const git = (cwd, ...a) => execFileSync('git', ['-C', cwd, ...a], { encoding: 'utf8', maxBuffer: 1 << 28 });

/** Retire les dossiers devenus vides sous `dir` (après le retrait des fichiers suivis). */
function pruneEmpty(dir) {
  if (!existsSync(dir) || !statSync(dir).isDirectory()) return;
  for (const entry of readdirSync(dir)) pruneEmpty(join(dir, entry));
  if (readdirSync(dir).length === 0) rmdirSync(dir);
}

/** Chaque dossier sous les chemins gérés : sa date et ses entrées (triées). */
function dirsOf(to) {
  const out = new Map();
  const walk = (rel) => {
    const abs = join(to, rel);
    if (!existsSync(abs) || !statSync(abs).isDirectory()) return;
    const entries = readdirSync(abs, { withFileTypes: true });
    out.set(rel, { mtime: statSync(abs).mtime, children: entries.map((e) => e.name).sort() });
    for (const e of entries) if (e.isDirectory()) walk(join(rel, e.name));
  };
  for (const p of MIRRORED) walk(p);
  return out;
}

function cargoMetadata(to, locked) {
  // SANS `--no-deps` : c'est la résolution complète qui réécrit (élague) le verrou.
  const r = spawnSync('cargo', ['metadata', '--offline', '--format-version', '1',
    ...(locked ? ['--locked'] : []), '--manifest-path', join(to, 'Cargo.toml')],
  { cwd: to, encoding: 'utf8', maxBuffer: 1 << 28 });
  if (r.status !== 0) fail(`cargo metadata${locked ? ' --locked' : ''} a échoué :\n${r.stderr.slice(-2000)}`);
}

const { from, rev, to } = args();
// Seuls les chemins GÉRÉS doivent être propres : le script n'écrit nulle part ailleurs.
const dirty = git(to, 'status', '--porcelain', '--', ...MIRRORED, ...DERIVED).trim();
if (dirty) fail(`des chemins gérés ont des changements non commités dans ${to} :\n${dirty}`);
const sha = git(from, 'rev-parse', '--verify', `${rev}^{commit}`).trim();
const present = MIRRORED.filter((p) => git(from, 'ls-tree', '--name-only', sha, '--', p).trim() !== '');

// Les dates d'avant de chaque fichier géré, rendues plus bas à ceux qui n'ont pas changé.
const previous = new Map(git(to, 'ls-files', '-z', '--', ...MIRRORED, ...DERIVED).split('\0').filter(Boolean)
  .filter((f) => existsSync(join(to, f))).map((f) => [f, statSync(join(to, f)).mtime]));
const previousDirs = dirsOf(to);

// 2. Les chemins recopiés : les fichiers suivis de la cible partent, ceux du commit arrivent.
for (const file of git(to, 'ls-files', '-z', '--', ...MIRRORED).split('\0').filter(Boolean)) {
  rmSync(join(to, file), { force: true });
}
for (const p of MIRRORED) pruneEmpty(join(to, p));
const archive = spawnSync('git', ['-C', from, 'archive', '--format=tar', sha, '--', ...present], { maxBuffer: 1 << 30 });
if (archive.status !== 0) fail(`git archive a échoué : ${archive.stderr}`);
const untar = spawnSync('tar', ['-x', '-f', '-', '-C', to], { input: archive.stdout });
if (untar.status !== 0) fail(`tar a échoué : ${untar.stderr}`);

// 3. L'espace cargo racine, dérivé puis élagué par cargo, et vérifié.
const cloneManifest = git(from, 'show', `${sha}:Cargo.toml`);
const cloneLock = git(from, 'show', `${sha}:Cargo.lock`);
writeFileSync(join(to, 'Cargo.toml'), deriveRootManifest(cloneManifest));
writeFileSync(join(to, 'Cargo.lock'), cloneLock);
cargoMetadata(to, false); // élague le verrou (aucune version ne bouge : cargo garde celles du verrou)
const trimmed = readFileSync(join(to, 'Cargo.lock'), 'utf8');
writeFileSync(join(to, 'Cargo.toml'), deriveRootManifest(cloneManifest, lockNames(trimmed)));
cargoMetadata(to, true);
const problems = lockSubsetProblems(cloneLock, trimmed);
if (problems.length) fail(`le verrou élagué s'écarte de celui du clone :\n  ${problems.join('\n  ')}`);

// 4. Les dates, AVANT l'index (qui garde la date qu'il voit) : comparé à l'index (= HEAD, chemins propres).
const wanted = new Set(git(from, 'ls-tree', '-r', '-z', '--name-only', sha, '--', ...present).split('\0').filter(Boolean));
const changed = new Set(git(to, 'diff', '--name-only', '-z', '--', ...MIRRORED, ...DERIVED).split('\0').filter(Boolean));
for (const [file, time] of mtimePlan(previous, [...wanted, ...DERIVED], changed, new Date())) {
  utimesSync(join(to, file), time, time);
}
const currentDirs = new Map([...dirsOf(to)].map(([dir, { children }]) => [dir, children]));
for (const [dir, time] of dirMtimePlan(previousDirs, currentDirs, new Date())) utimesSync(join(to, dir), time, time);

// 5. L'index, et le résumé. Un fichier que le `.gitignore` de la cible masquerait (`vendor/`,
// `build/`…) manquerait en silence : la liste indexée doit être exactement celle du commit.
git(to, 'add', '-A', '--', ...MIRRORED, ...DERIVED);
const indexed = new Set(git(to, 'ls-files', '-z', '--', ...MIRRORED).split('\0').filter(Boolean));
const missing = [...wanted].filter((f) => !indexed.has(f));
const extra = [...indexed].filter((f) => !wanted.has(f));
if (missing.length || extra.length) {
  fail(`index ≠ commit du clone (un .gitignore de la cible ?) :\n  manquants : ${missing.slice(0, 20).join(', ')}` +
    `${missing.length > 20 ? ` … (${missing.length})` : ''}\n  en trop : ${extra.slice(0, 20).join(', ')}`);
}
const stat = git(to, 'diff', '--cached', '--shortstat').trim() || 'aucun changement';
console.log(`official-sync : clone ${sha.slice(0, 9)} → ${to}\n  ${stat}\n  à relire, puis : git commit -m "sync(bureau) : clone ${sha.slice(0, 9)}"`);
