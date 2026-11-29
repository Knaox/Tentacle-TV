#!/usr/bin/env node
// Recopie le bureau GPUI (et le moteur qu'il emploie) d'un COMMIT du clone du chantier
// (`Tentacle-Coeur`) dans un worktree du dépôt officiel (`Tentacle-TV`), À SA PLACE d'ici
// (`official-sync-paths.mjs` : `desktop/` → `apps/desktop/`…) — rejouable à chaque tête :
//
//   node desktop/packaging/official-sync.mjs --from <clone> --rev <sha> --to <worktree Tentacle-TV>
//   node desktop/packaging/official-sync.mjs --from <clone> --rev <sha> --to <worktree> --check
//
// 1. refuse des changements non commités dans un chemin GÉRÉ de la cible, ou un `--rev` qui
//    n'est pas un commit du clone (le reste de la cible peut être en cours de travail) ;
// 2. chemins recopiés : retire leurs fichiers SUIVIS dans la cible (jamais un fichier ignoré ni un
//    dossier entier), puis `git archive` de chacun À SA PLACE, et réécrit les chemins de ses textes ;
// 3. dérive `Cargo.toml` et `Cargo.lock` racine (`official-sync-lib.mjs`) et VÉRIFIE que le verrou
//    élagué n'ajoute ni ne monte rien ;
// 4. les dates : seul ce qui a CHANGÉ prend l'heure actuelle, le reste garde la sienne (`mtimePlan`) ;
// 5. `git add` de ce qu'il gère, et le résumé. Il ne commite PAS : c'est un geste à part, relu.
// `--check` fait 2 et 3 dans un dossier jetable et compare au HEAD de la cible : rien n'est écrit,
// et il sort en erreur au moindre écart (la cible est-elle exactement ce commit du clone ?).
import { execFileSync, spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, mkdtempSync, readFileSync, readdirSync, rmSync, rmdirSync, statSync, utimesSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { DERIVED, MIRRORED, deriveRootManifest, dirMtimePlan, lockNames, lockSubsetProblems, mtimePlan } from './official-sync-lib.mjs';
import { SPECIAL, placeOf, rewritable, rewriteText } from './official-sync-paths.mjs';

function args() {
  const out = { check: false };
  const argv = process.argv.slice(2);
  for (let i = 0; i < argv.length; i += 1) {
    if (argv[i] === '--check') { out.check = true; continue; }
    const m = /^--(from|rev|to)$/.exec(argv[i]);
    if (!m) fail(`argument inconnu : ${argv[i]} (attendus : --from <clone> --rev <sha> --to <worktree> [--check])`);
    out[m[1]] = argv[(i += 1)];
  }
  for (const k of ['from', 'rev', 'to']) if (!out[k]) fail(`--${k} manquant`);
  return { from: resolve(out.from), rev: out.rev, to: resolve(out.to), check: out.check };
}

function fail(message) {
  console.error(`official-sync : ${message}`);
  process.exit(1);
}

const git = (cwd, ...a) => execFileSync('git', ['-C', cwd, ...a], { encoding: 'utf8', maxBuffer: 1 << 28 });
const list = (text) => text.split('\0').filter(Boolean);

/** Retire les dossiers devenus vides sous `dir` (après le retrait des fichiers suivis). */
function pruneEmpty(dir) {
  if (!existsSync(dir) || !statSync(dir).isDirectory()) return;
  for (const entry of readdirSync(dir)) pruneEmpty(join(dir, entry));
  if (readdirSync(dir).length === 0) rmdirSync(dir);
}

/** Chaque dossier sous les chemins gérés : sa date et ses entrées (triées). */
function dirsOf(to, places) {
  const out = new Map();
  const walk = (rel) => {
    const abs = join(to, rel);
    if (!existsSync(abs) || !statSync(abs).isDirectory()) return;
    const entries = readdirSync(abs, { withFileTypes: true });
    out.set(rel, { mtime: statSync(abs).mtime, children: entries.map((e) => e.name).sort() });
    for (const e of entries) if (e.isDirectory()) walk(join(rel, e.name));
  };
  for (const p of places) walk(p);
  return out;
}

function cargoMetadata(dir, locked) {
  // SANS `--no-deps` : c'est la résolution complète qui réécrit (élague) le verrou.
  const r = spawnSync('cargo', ['metadata', '--offline', '--format-version', '1',
    ...(locked ? ['--locked'] : []), '--manifest-path', join(dir, 'Cargo.toml')],
  { cwd: dir, encoding: 'utf8', maxBuffer: 1 << 28 });
  if (r.status !== 0) fail(`cargo metadata${locked ? ' --locked' : ''} a échoué :\n${r.stderr.slice(-2000)}`);
}

/** Écrit le commit du clone, à ses places, dans `dest` ; rend `[chemin du clone, place]` de chaque fichier. */
function extract(from, sha, present, dest) {
  const files = [];
  for (const source of present) {
    const target = placeOf(source);
    const isTree = git(from, 'cat-file', '-t', `${sha}:${source}`).trim() === 'tree';
    if (!isTree && target !== source) fail(`un fichier seul ne change pas de place (${source})`);
    // Un dossier part à sa place par son arbre et un préfixe : `git archive --prefix=<place>/ <sha>:<dossier>`.
    const archiveArgs = isTree ? [`--prefix=${target}/`, `${sha}:${source}`] : [sha, '--', source];
    const archive = spawnSync('git', ['-C', from, 'archive', '--format=tar', ...archiveArgs], { maxBuffer: 1 << 30 });
    if (archive.status !== 0) fail(`git archive ${source} a échoué : ${archive.stderr}`);
    const untar = spawnSync('tar', ['-x', '-f', '-', '-C', dest], { input: archive.stdout });
    if (untar.status !== 0) fail(`tar a échoué : ${untar.stderr}`);
    for (const file of list(git(from, 'ls-tree', '-r', '-z', '--name-only', sha, '--', source))) files.push([file, placeOf(file)]);
  }
  const seen = new Map();
  for (const [file, target] of files) {
    if (seen.has(target)) fail(`deux fichiers du clone vont à la même place (${seen.get(target)}, ${file} → ${target})`);
    seen.set(target, file);
  }
  // Les textes, à leur place : leurs chemins suivent (`official-sync-paths.mjs`).
  const hits = new Set();
  let rewritten = 0;
  for (const [file, target] of files) {
    if (!rewritable(file)) continue;
    const abs = join(dest, target);
    const bytes = readFileSync(abs);
    const text = bytes.toString('utf8');
    if (bytes.includes(0) || !Buffer.from(text, 'utf8').equals(bytes)) continue; // pas un texte UTF-8 : à l'octet
    let out;
    try { out = rewriteText(file, text, hits); } catch (why) { fail(why.message); }
    if (out !== text) { writeFileSync(abs, out); rewritten += 1; }
  }
  const missed = SPECIAL.map(([file]) => file).filter((file) => !hits.has(file));
  if (missed.length) fail(`réécritures nommées sans fichier dans le commit (${missed.join(', ')}) : la règle est à revoir`);
  return { files, rewritten };
}

/** Le `Cargo.toml` et le `Cargo.lock` racine, dérivés dans `dir`, vérifiés. */
function derive(from, sha, dir) {
  const cloneManifest = git(from, 'show', `${sha}:Cargo.toml`);
  const cloneLock = git(from, 'show', `${sha}:Cargo.lock`);
  writeFileSync(join(dir, 'Cargo.toml'), deriveRootManifest(cloneManifest));
  writeFileSync(join(dir, 'Cargo.lock'), cloneLock);
  cargoMetadata(dir, false); // élague le verrou (aucune version ne bouge : cargo garde celles du verrou)
  const trimmed = readFileSync(join(dir, 'Cargo.lock'), 'utf8');
  writeFileSync(join(dir, 'Cargo.toml'), deriveRootManifest(cloneManifest, lockNames(trimmed)));
  cargoMetadata(dir, true);
  const problems = lockSubsetProblems(cloneLock, trimmed);
  if (problems.length) fail(`le verrou élagué s'écarte de celui du clone :\n  ${problems.join('\n  ')}`);
}

const blobId = (bytes) => createHash('sha1').update(`blob ${bytes.length}\0`).update(bytes).digest('hex');
const show = (label, paths) => (paths.length ? `\n  ${label} (${paths.length}) : ${paths.slice(0, 15).join(', ')}${paths.length > 15 ? ' …' : ''}` : '');

/** `--check` : le commit du clone, à ses places, dans un dossier jetable, comparé au HEAD de la cible. */
function checkOnly(from, sha, present, to, managed) {
  const dest = mkdtempSync(join(tmpdir(), 'official-sync-check-'));
  try {
    const { files } = extract(from, sha, present, dest);
    derive(from, sha, dest);
    const head = new Map(list(git(to, 'ls-tree', '-r', '-z', 'HEAD', '--', ...managed))
      .map((line) => { const [meta, path] = line.split('\t'); return [path, meta.split(' ')[2]]; }));
    const wanted = new Map([...files.map(([, target]) => target), ...DERIVED]
      .map((path) => [path, blobId(readFileSync(join(dest, path)))]));
    const differ = [...wanted].filter(([path, id]) => head.has(path) && head.get(path) !== id).map(([path]) => path);
    const missing = [...wanted.keys()].filter((path) => !head.has(path));
    const extra = [...head.keys()].filter((path) => !wanted.has(path));
    if (differ.length || missing.length || extra.length) {
      console.error(`official-sync --check : HEAD de ${to} ≠ clone ${sha.slice(0, 9)}${show('différents', differ)}` +
        `${show('absents de HEAD', missing)}${show('en trop dans HEAD', extra)}`);
      return 1;
    }
    console.log(`official-sync --check : HEAD de ${to} = clone ${sha.slice(0, 9)} à ses places (${wanted.size} fichiers) — aucun écart`);
    return 0;
  } finally {
    rmSync(dest, { recursive: true, force: true }); // le dossier jetable de CETTE vérification, rien d'autre
  }
}

const { from, rev, to, check } = args();
const places = [...new Set(MIRRORED.map(placeOf))];
const managed = [...places, ...DERIVED];
const sha = git(from, 'rev-parse', '--verify', `${rev}^{commit}`).trim();
const present = MIRRORED.filter((p) => git(from, 'ls-tree', '--name-only', sha, '--', p).trim() !== '');
if (check) process.exit(checkOnly(from, sha, present, to, managed));

// Seuls les chemins GÉRÉS doivent être propres : le script n'écrit nulle part ailleurs.
const dirty = git(to, 'status', '--porcelain', '--', ...managed).trim();
if (dirty) fail(`des chemins gérés ont des changements non commités dans ${to} :\n${dirty}`);
// Les dates d'avant de chaque fichier géré, rendues plus bas à ceux qui n'ont pas changé.
const previous = new Map(list(git(to, 'ls-files', '-z', '--', ...managed))
  .filter((f) => existsSync(join(to, f))).map((f) => [f, statSync(join(to, f)).mtime]));
const previousDirs = dirsOf(to, places);
for (const file of list(git(to, 'ls-files', '-z', '--', ...places))) rmSync(join(to, file), { force: true });
for (const p of places) pruneEmpty(join(to, p));
const { files, rewritten } = extract(from, sha, present, to);
derive(from, sha, to);

// Les dates, AVANT l'index (qui garde la date qu'il voit) : comparé à l'index (= HEAD, chemins propres).
const wanted = new Set(files.map(([, target]) => target));
const changed = new Set(list(git(to, 'diff', '--name-only', '-z', '--', ...managed)));
for (const [file, time] of mtimePlan(previous, [...wanted, ...DERIVED], changed, new Date())) {
  utimesSync(join(to, file), time, time);
}
const currentDirs = new Map([...dirsOf(to, places)].map(([dir, { children }]) => [dir, children]));
for (const [dir, time] of dirMtimePlan(previousDirs, currentDirs, new Date())) utimesSync(join(to, dir), time, time);

// L'index, et le résumé. Un fichier que le `.gitignore` de la cible masquerait (`vendor/`,
// `build/`…) manquerait en silence : la liste indexée doit être exactement celle du commit.
git(to, 'add', '-A', '--', ...managed);
const indexed = new Set(list(git(to, 'ls-files', '-z', '--', ...places)));
const missing = [...wanted].filter((f) => !indexed.has(f));
const extra = [...indexed].filter((f) => !wanted.has(f));
if (missing.length || extra.length) {
  fail(`index ≠ commit du clone (un .gitignore de la cible ?) :\n  manquants : ${missing.slice(0, 20).join(', ')}` +
    `${missing.length > 20 ? ` … (${missing.length})` : ''}\n  en trop : ${extra.slice(0, 20).join(', ')}`);
}
const stat = git(to, 'diff', '--cached', '--shortstat').trim() || 'aucun changement';
console.log(`official-sync : clone ${sha.slice(0, 9)} → ${to} (${rewritten} textes aux chemins réécrits)\n  ${stat}\n` +
  `  à relire, puis : git commit -m "sync(bureau) : clone ${sha.slice(0, 9)}"`);
