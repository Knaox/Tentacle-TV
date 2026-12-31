/**
 * Chaque import vise le fichier qui définit le nom, plus le baril du paquet :
 * `import { tvRuntime } from "@tentacle-tv/tv-core"` lit `tv-core/src/titles/…`
 * et rien d'autre. Le code écrit ne change pas ; seul le paquet construit
 * perd ce que l'app n'emploie jamais, et n'évalue le reste qu'à son usage.
 *
 * Android TV seulement : le démarrage d'une box à 2 Go y passe l'essentiel de
 * son temps. L'Apple TV garde ses imports tels quels.
 */
const path = require("path");
const { createExportIndex } = require("./exportIndex");

let index = null;

module.exports = function directImports({ types: t }) {
  /** Un import relatif, sans extension : Metro choisit la variante de plateforme. */
  const requestTo = (from, file) => {
    const relative = path.relative(path.dirname(from), file).replace(/\.tsx?$/, "").split(path.sep).join("/");
    return relative.startsWith(".") ? relative : `./${relative}`;
  };
  const nameOf = (node) => node.name ?? node.value;

  /** Répartit des spécificateurs par fichier d'origine ; ceux qu'on ne sait pas suivre restent. */
  function split(from, request, specifiers, importedName) {
    const kept = [];
    const moved = new Map();
    for (const specifier of specifiers) {
      const name = importedName(specifier);
      const origin = name ? index.originOf(from, request, name) : null;
      if (!origin) kept.push(specifier);
      else {
        const list = moved.get(origin.file) ?? moved.set(origin.file, []).get(origin.file);
        list.push({ specifier, name: origin.name });
      }
    }
    return { kept, moved };
  }

  return {
    name: "tentacle-direct-imports",
    visitor: {
      Program: {
        enter(program, state) {
          const from = state.file.opts.filename;
          if (state.file.opts.caller?.platform !== "android" || !from || from.includes(`${path.sep}node_modules${path.sep}`)) return;
          index ??= createExportIndex();
          let changed = false;
          const body = [];
          for (const node of program.node.body) {
            const isImport = t.isImportDeclaration(node) && node.importKind !== "type";
            const isRelay = t.isExportNamedDeclaration(node) && node.source && node.exportKind !== "type";
            if (!isImport && !isRelay) {
              body.push(node);
              continue;
            }
            const { kept, moved } = split(from, node.source.value, node.specifiers, (s) =>
              isImport ? t.isImportSpecifier(s) && nameOf(s.imported) : t.isExportSpecifier(s) && nameOf(s.local));
            if (!moved.size) {
              body.push(node);
              continue;
            }
            changed = true;
            for (const [file, list] of moved) {
              const source = t.stringLiteral(requestTo(from, file));
              const specifiers = list.map(({ specifier, name }) => {
                if (isRelay) return t.exportSpecifier(t.identifier(name), specifier.exported);
                const copy = t.importSpecifier(specifier.local, t.identifier(name));
                copy.importKind = specifier.importKind;
                return copy;
              });
              body.push(t.inherits(isImport ? t.importDeclaration(specifiers, source) : t.exportNamedDeclaration(null, specifiers, source), node));
            }
            if (kept.length) body.push({ ...node, specifiers: kept });
          }
          if (!changed) return;
          program.node.body = body;
          program.scope.crawl();
        },
      },
    },
  };
};
