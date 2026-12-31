/**
 * Où vit VRAIMENT ce qu'un baril exporte. `packages/shared`, `api-client`,
 * `tv-core` et `theme` se lisent par leur `index.ts`, des centaines de
 * `export * from` : importer un seul nom y évalue tout le paquet — Octave,
 * l'administration et le bureau compris, que l'app TV n'affiche jamais.
 *
 * Ce module lit les sources une fois et rend, pour chaque baril, le fichier et
 * le nom d'origine de chacun de ses exports. `directImports.js` (Babel) s'en
 * sert pour viser le fichier lui-même ; `metro.config.js` en tire l'empreinte
 * du cache (un export qui déménage refait les fichiers qui l'importent).
 */
const crypto = require("crypto");
const fs = require("fs");
const path = require("path");

const PACKAGES = path.resolve(__dirname, "../../../packages");
const NAMES = ["shared", "api-client", "tv-core", "theme"];
const EXTENSIONS = [".ts", ".tsx"];

const parser = require(require.resolve("@babel/parser", { paths: [require.resolve("@babel/core", { paths: [require.resolve("@react-native/babel-preset")] })] }));

/** Les noms d'un dossier, lus une fois : interroger le disque à chaque essai d'extension coûtait plus que tout le reste. */
const listings = new Map();
function hasFile(file) {
  const dir = path.dirname(file);
  if (!listings.has(dir)) {
    let entries = [];
    try {
      entries = fs.readdirSync(dir, { withFileTypes: true });
    } catch {
      // Le dossier n'existe pas : rien ne s'y trouve.
    }
    listings.set(dir, new Set(entries.filter((e) => e.isFile()).map((e) => e.name)));
  }
  return listings.get(dir).has(path.basename(file));
}

/** Le fichier source d'un import relatif, ou `null` (un JSON, un fichier absent). */
function resolveSource(from, request) {
  const base = path.resolve(path.dirname(from), request);
  for (const candidate of [base, ...EXTENSIONS.map((e) => base + e), ...EXTENSIONS.map((e) => path.join(base, `index${e}`))]) {
    if (/\.tsx?$/.test(candidate) && hasFile(candidate)) return candidate;
  }
  return null;
}

/** Les exports d'un fichier : les siens, ceux qu'il relaie nommément, et ses `export *`. */
function readModule(file) {
  const out = { own: new Set(), relayed: new Map(), stars: [] };
  const { program } = parser.parse(fs.readFileSync(file, "utf8"), { sourceType: "module", plugins: ["typescript", "jsx"] });
  const imported = new Map();
  for (const node of program.body) {
    if (node.type !== "ImportDeclaration") continue;
    for (const s of node.specifiers) {
      if (s.type === "ImportSpecifier") imported.set(s.local.name, { source: node.source.value, name: s.imported.name ?? s.imported.value });
    }
  }
  const declare = (pattern) => {
    if (!pattern) return;
    if (pattern.type === "Identifier") out.own.add(pattern.name);
    else if (pattern.type === "ObjectPattern") pattern.properties.forEach((p) => declare(p.value ?? p.argument));
    else if (pattern.type === "ArrayPattern") pattern.elements.forEach(declare);
    else if (pattern.type === "AssignmentPattern") declare(pattern.left);
  };
  for (const node of program.body) {
    if (node.type === "ExportAllDeclaration") out.stars.push(node.source.value);
    if (node.type !== "ExportNamedDeclaration") continue;
    if (node.declaration) {
      if (node.declaration.declarations) node.declaration.declarations.forEach((d) => declare(d.id));
      else declare(node.declaration.id);
    }
    for (const s of node.specifiers) {
      const name = s.exported.name ?? s.exported.value;
      if (s.type !== "ExportSpecifier") out.own.add(name); // `export * as ns` : le baril lui-même
      else if (node.source) out.relayed.set(name, { source: node.source.value, name: s.local.name ?? s.local.value });
      else if (imported.has(s.local.name)) out.relayed.set(name, imported.get(s.local.name));
      else out.own.add(name);
    }
  }
  return out;
}

/** Lit les paquets à la demande ; un même index sert toute une construction. */
function createExportIndex() {
  const modules = new Map();
  const exportsOf = new Map();
  const moduleOf = (file) => {
    if (!modules.has(file)) modules.set(file, readModule(file));
    return modules.get(file);
  };

  const entries = new Map();
  for (const name of NAMES) {
    const manifest = JSON.parse(fs.readFileSync(path.join(PACKAGES, name, "package.json"), "utf8"));
    for (const [subpath, target] of Object.entries(manifest.exports)) entries.set(manifest.name + subpath.slice(1), path.join(PACKAGES, name, target));
  }

  /** Le fichier que vise un import, s'il est de nos paquets. */
  function fileOf(from, request) {
    if (entries.has(request)) return entries.get(request);
    if (!request.startsWith(".") || !from.startsWith(PACKAGES + path.sep)) return null;
    return resolveSource(from, request);
  }

  /** Nom exporté → `{ file, name }` d'origine, pour un fichier. Deux barils qui se relisent l'un l'autre : le second
   *  lit ce que le premier a déjà rassemblé, sans repartir. */
  function exportsOfFile(file) {
    if (exportsOf.has(file)) return exportsOf.get(file);
    const all = new Map();
    exportsOf.set(file, all);
    const read = moduleOf(file);
    for (const name of read.own) all.set(name, { file, name });
    for (const [name, relay] of read.relayed) {
      if (all.has(name)) continue;
      const target = fileOf(file, relay.source);
      const origin = target ? exportsOfFile(target).get(relay.name) : null;
      all.set(name, origin ?? { file, name });
    }
    for (const star of read.stars) {
      const target = fileOf(file, star);
      if (!target) continue;
      for (const [name, origin] of exportsOfFile(target)) if (name !== "default" && !all.has(name)) all.set(name, origin);
    }
    return all;
  }

  /** L'origine d'un nom importé, ou `null` s'il faut garder l'import tel quel. */
  const originOf = (from, request, name) => {
    const target = fileOf(from, request);
    if (!target) return null;
    const origin = exportsOfFile(target).get(name);
    return origin && origin.file !== target ? origin : null;
  };

  /** L'empreinte de toutes les origines : elle entre dans la clé du cache de Metro. */
  const fingerprint = () => {
    const hash = crypto.createHash("sha256");
    for (const [request, file] of [...entries].sort()) {
      for (const [name, origin] of [...exportsOfFile(file)].sort((a, b) => (a[0] < b[0] ? -1 : 1))) {
        hash.update(`${request} ${name} ${path.relative(PACKAGES, origin.file)} ${origin.name}\n`);
      }
    }
    return hash.digest("hex").slice(0, 16);
  };

  return { originOf, fingerprint };
}

module.exports = { createExportIndex };
