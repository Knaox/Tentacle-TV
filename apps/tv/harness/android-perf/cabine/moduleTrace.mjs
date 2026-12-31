// Ce que le JavaScript ÉVALUE au lancement : chaque module du paquet compté
// et chronométré à son premier `require`, sur l'appareil. L'app instrumentée
// l'écrit au journal 12 s après son départ ; on le dépouille par paquet.
import fs from "node:fs";

const DUMP_AFTER_MS = 12_000;
const FACTORY = "factory(global, metroRequire, metroImportDefault, metroImportAll, moduleObject, moduleObject.exports, dependencyMap);";

/** Le paquet instrumenté : le temps PROPRE de chaque module (sans ceux qu'il appelle). */
export function instrument(js) {
  if (!js.includes(FACTORY)) throw new Error("le chargeur de modules de Metro a changé : moduleTrace à revoir");
  const timed = `
      var __t = global.__trace, __now = global.nativePerformanceNow || Date.now;
      if (!__t) {
        __t = global.__trace = { start: __now(), stack: [], rows: [], entry: 0, armed: false };
      }
      // Les minuteries n'existent qu'une fois React Native en place.
      if (!__t.armed && typeof global.setTimeout === 'function') {
        __t.armed = true;
        global.setTimeout(function () {
          var rows = __t.rows, size = 60;
          global.nativeLoggingHook('[modules] départ ' + Math.round(__t.entry - __t.start) + ' ' + rows.length, 1);
          for (var i = 0; i < rows.length; i += size) global.nativeLoggingHook('[modules] ' + rows.slice(i, i + size).join(' '), 1);
          global.nativeLoggingHook('[modules] fin', 1);
        }, ${DUMP_AFTER_MS});
      }
      var __from = __now(), __frame = { inner: 0 };
      __t.stack.push(__frame);
      try { ${FACTORY} } finally {
        __t.stack.pop();
        var __spent = __now() - __from;
        if (__t.stack.length) __t.stack[__t.stack.length - 1].inner += __spent;
        __t.rows.push(moduleId + ':' + (__spent - __frame.inner).toFixed(2) + ':' + Math.round(__from - __t.start));
      }`;
  return `${js.replace(FACTORY, timed).replace(/\n__r\(0\);/, "\n__r(0);globalThis.__trace.entry=(globalThis.nativePerformanceNow||Date.now)();")}`;
}

/** Numéro de module → fichier source, par la carte des sources. */
export function moduleNames(js, mapText) {
  const map = JSON.parse(mapText);
  const alphabet = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
  const values = Object.fromEntries([...alphabet].map((c, i) => [c, i]));
  const lines = js.split("\n");
  const names = {};
  let source = 0;
  let current = null;
  map.mappings.split(";").forEach((line, index) => {
    if (lines[index]?.startsWith("__d(")) current = null;
    for (const segment of line ? line.split(",") : []) {
      const fields = [];
      for (let i = 0; i < segment.length; ) {
        let shift = 0;
        let value = 0;
        let digit;
        do {
          digit = values[segment[i++]];
          value |= (digit & 31) << shift;
          shift += 5;
        } while (digit & 32);
        fields.push(value & 1 ? -(value >> 1) : value >> 1);
      }
      if (fields.length > 1) {
        source += fields[1];
        current ??= map.sources[source];
      }
    }
    const end = lines[index]?.match(/^\},(\d+),\[/);
    if (end) names[end[1]] = current ?? "?";
  });
  return names;
}

export const packageOf = (file) => {
  const inner = file.split("node_modules/").pop();
  if (file.includes("node_modules/")) return inner.split("/").slice(0, inner.startsWith("@") ? 2 : 1).join("/");
  const own = file.match(/(apps|packages)\/([^/]+)\/(?:src\/)?([^/]+)/);
  return own ? `${own[2]}/${own[3]}` : file;
};

/** Le journal de l'app → ce qui s'est évalué, par paquet et par module. */
export function readTrace(log, names) {
  const body = [...log.matchAll(/\[modules\] (.*)/g)].map((m) => m[1].trim());
  const head = body.find((line) => line.startsWith("départ"))?.split(" ");
  if (!head) return null;
  const rows = body.filter((line) => /^\d/.test(line)).flatMap((line) => line.split(" ")).map((cell) => {
    const [id, ms, at] = cell.split(":");
    return { file: names[id] ?? `module ${id}`, ms: Number(ms), at: Number(at) };
  });
  const groups = {};
  for (const row of rows) {
    const group = (groups[packageOf(row.file)] ??= { modules: 0, ms: 0 });
    group.modules++;
    group.ms += row.ms;
  }
  return { entryMs: Number(head[1]), modules: rows.length, atEntry: rows.filter((r) => r.at <= Number(head[1])).length, rows, groups };
}

export function describeTrace(trace) {
  const top = (list, n) => list.sort((a, b) => b[1] - a[1]).slice(0, n);
  return [
    `  JavaScript : ${trace.atEntry} modules évalués en ${trace.entryMs} ms avant le premier rendu, ${trace.modules} au bout de ${DUMP_AFTER_MS / 1000} s (${Math.round(trace.rows.reduce((n, r) => n + r.ms, 0))} ms en tout)`,
    ...top(Object.entries(trace.groups).map(([k, v]) => [`${k} (${v.modules})`, v.ms]), 18).map(([k, ms]) => `    ${ms.toFixed(1).padStart(7)} ms  ${k}`),
    "    — les plus lents :",
    ...top(trace.rows.map((r) => [r.file.replace(/.*(apps|packages|node_modules)\//, ""), r.ms]), 12).map(([k, ms]) => `    ${ms.toFixed(1).padStart(7)} ms  ${k}`),
  ].join("\n");
}

export const saveNames = (file, js, map) => fs.writeFileSync(file, JSON.stringify(moduleNames(js, map)));
