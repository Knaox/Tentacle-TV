// Les relevés GLOBAUX de la référence (session `recette`, vague 4) : les jetons du thème tels que la page les
// calcule (`--*` de `:root`, par variante), les polices chargées, et les `@keyframes` de la feuille livrée.
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { CEF_WEB_ROOT } from "./host.mjs";

const TOKENS = `(() => {
  const names = new Set();
  const visit = (rules) => { for (const rule of rules) {
    if (rule.style) for (const p of rule.style) if (p.startsWith("--")) names.add(p);
    if (rule.cssRules) visit(rule.cssRules);
  } };
  for (const sheet of document.styleSheets) { try { visit(sheet.cssRules); } catch { /* feuille d'une autre origine */ } }
  const cs = getComputedStyle(document.documentElement);
  const out = {};
  for (const n of [...names].sort()) { const v = cs.getPropertyValue(n).trim(); if (v) out[n] = v; }
  return JSON.stringify({ html: { ...document.documentElement.dataset }, body: { background: getComputedStyle(document.body).backgroundColor,
    color: getComputedStyle(document.body).color, font: getComputedStyle(document.body).fontFamily, size: getComputedStyle(document.body).fontSize },
    fonts: [...document.fonts].filter((f) => f.status === "loaded").map((f) => f.family + " " + f.weight + " " + f.style), tokens: out });
})()`;

/** Les jetons calculés d'une variante : `global/jetons.<variante>.json` (une fois). */
export async function dumpTokens(cdp, out, variant) {
  const dir = join(out, "global");
  const file = join(dir, `jetons.${variant}.json`);
  if (existsSync(file)) return;
  mkdirSync(dir, { recursive: true });
  writeFileSync(file, JSON.stringify(JSON.parse(await cdp.eval(TOKENS)), null, 1));
}

/** Les `@keyframes` de la feuille livrée à l'app CEF : `global/keyframes.css` (lu dans le build, sans app). */
export function dumpKeyframes(out) {
  const dir = join(out, "global");
  mkdirSync(dir, { recursive: true });
  const assets = join(CEF_WEB_ROOT, "assets");
  const found = new Map();
  for (const name of readdirSync(assets).filter((f) => f.endsWith(".css"))) {
    const css = readFileSync(join(assets, name), "utf8");
    for (let at = css.indexOf("@keyframes"); at >= 0; at = css.indexOf("@keyframes", at + 1)) {
      let depth = 0;
      let end = css.indexOf("{", at);
      const head = css.slice(at + 10, end).trim();
      for (; end < css.length; end++) {
        if (css[end] === "{") depth++;
        else if (css[end] === "}" && --depth === 0) break;
      }
      if (!found.has(head)) found.set(head, css.slice(at, end + 1).replace(/\{/g, " {\n  ").replace(/\}/g, "\n}\n").replace(/;/g, ";\n  ").replace(/\n\s*\n/g, "\n"));
    }
  }
  const text = [...found.entries()].sort(([a], [b]) => a.localeCompare(b)).map(([, body]) => body).join("\n");
  writeFileSync(join(dir, "keyframes.css"), `/* ${found.size} @keyframes de la feuille livrée (web-cef-dist/assets/*.css), triés par nom */\n\n${text}`);
  return found.size;
}
