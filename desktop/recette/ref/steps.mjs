// Les gestes d'un ÉTAT de la référence (session `recette`, vague 4) : survol, clic, saisie, touches, molette —
// joués par de VRAIS évènements d'entrée de CDP (le survol et le focus de la page s'en suivent), jamais devant
// l'utilisateur (la fenêtre reste derrière : CDP n'a pas besoin du focus du système).
import { sleep } from "../lib/cdp.mjs";

/** Le centre (points de la fenêtre) du n-ième nœud VISIBLE d'un sélecteur ; `text` filtre par libellé. */
export async function locate(cdp, { css, text, label, index = 0, scroll = true }) {
  const expr = `(() => {
    const want = ${JSON.stringify({ css: css ?? null, text: text ?? null, label: label ?? null, index, scroll })};
    const norm = (s) => String(s ?? "").replace(/\\s+/g, " ").trim();
    let pool = [...document.querySelectorAll(want.css ?? "button, a, [role=button], [role=tab], [role=menuitem], [role=menuitemradio], [role=option], [role=switch], [role=radio], summary, label")];
    if (want.label) pool = pool.filter((e) => e.getAttribute("aria-label") === want.label || e.getAttribute("title") === want.label);
    if (want.text) { const texts = [].concat(want.text); pool = pool.filter((e) => texts.some((t) => norm(e.innerText) === t || norm(e.innerText).startsWith(t))); }
    pool = pool.filter((e) => { const r = e.getBoundingClientRect(); return r.width > 0 && r.height > 0; });
    const el = pool[want.index];
    if (!el) return null;
    if (want.scroll) { const r0 = el.getBoundingClientRect(); if (r0.top < 0 || r0.bottom > innerHeight) el.scrollIntoView({ block: "center", inline: "nearest" }); }
    const r = el.getBoundingClientRect();
    return { x: r.x + r.width / 2, y: r.y + r.height / 2, w: r.width, h: r.height, count: pool.length };
  })()`;
  const at = await cdp.eval(expr);
  if (at && (css || text || label)) await sleep(120);
  return at ? await cdp.eval(expr.replace('"scroll":true', '"scroll":false')) : null;
}

const mouse = (cdp, params) => cdp.send("Input.dispatchMouseEvent", { button: "none", ...params });

export async function hover(cdp, x, y) {
  for (const d of [-3, 0, 1]) {
    await mouse(cdp, { type: "mouseMoved", x: x + d, y: y + d });
    await sleep(60);
  }
}

export async function click(cdp, x, y) {
  await hover(cdp, x, y);
  await mouse(cdp, { type: "mousePressed", x, y, button: "left", buttons: 1, clickCount: 1 });
  await sleep(40);
  await mouse(cdp, { type: "mouseReleased", x, y, button: "left", buttons: 0, clickCount: 1 });
}

const KEYS = {
  Escape: [27, "Escape"], Enter: [13, "Enter"], Tab: [9, "Tab"], " ": [32, "Space"], ArrowLeft: [37, "ArrowLeft"],
  ArrowRight: [39, "ArrowRight"], ArrowUp: [38, "ArrowUp"], ArrowDown: [40, "ArrowDown"], Backspace: [8, "Backspace"],
  "/": [191, "Slash"], "?": [191, "Slash"], ",": [188, "Comma"],
};
/** Une touche, avec ses modificateurs (`meta`, `shift`, `alt`, `ctrl`) — les raccourcis de la page. */
export async function key(cdp, name, mods = {}) {
  const [code, codeName] = KEYS[name] ?? [name.toUpperCase().charCodeAt(0), `Key${name.toUpperCase()}`];
  const modifiers = (mods.alt ? 1 : 0) | (mods.ctrl ? 2 : 0) | (mods.meta ? 4 : 0) | (mods.shift ? 8 : 0);
  const base = { key: name, code: codeName, windowsVirtualKeyCode: code, nativeVirtualKeyCode: code, modifiers };
  const printable = name.length === 1 && !mods.meta && !mods.ctrl;
  // ⌘A dans un champ : la commande d'édition du navigateur (une touche synthétique seule ne sélectionne rien).
  const commands = mods.meta && name === "a" ? { commands: ["selectAll"] } : {};
  // Entrée porte son caractère : sans lui, un formulaire n'est pas envoyé (vu : aucune alerte après « Entrée »).
  const text = printable ? { text: name } : name === "Enter" && !modifiers ? { text: "\r" } : null;
  await cdp.send("Input.dispatchKeyEvent", { type: text ? "keyDown" : "rawKeyDown", ...base, ...commands, ...(text ?? {}) });
  await cdp.send("Input.dispatchKeyEvent", { type: "keyUp", ...base });
}

/**
 * Joue une étape. Rend `false` si la cible est introuvable (l'état est alors dit « manqué », jamais inventé).
 *   { hover: css | {css,text,label,index} }   { click: … }   { key: "k", meta: true }   { type: "texte" }
 *   { scroll: y }   { wheel: dy, at: [x, y] }   { wait: ms }   { eval: "js" }   { move: [x, y] }   { out: true }
 */
export async function play(cdp, step) {
  const target = (v) => (typeof v === "string" ? { css: v } : v);
  if (step.hover !== undefined || step.click !== undefined) {
    const at = await locate(cdp, target(step.hover ?? step.click));
    if (!at) return false;
    const x = at.x + (step.dx ?? 0);
    const y = at.y + (step.dy ?? 0);
    if (step.click !== undefined) await click(cdp, x, y);
    else await hover(cdp, x, y);
  } else if (step.key !== undefined) {
    await key(cdp, step.key, step);
  } else if (step.type !== undefined) {
    await cdp.send("Input.insertText", { text: step.type });
  } else if (step.scroll !== undefined) {
    await cdp.eval(`(() => { (document.scrollingElement ?? document.documentElement).scrollTo(0, ${Number(step.scroll)}); return true; })()`);
  } else if (step.wheel !== undefined) {
    const [x, y] = step.at ?? [720, 500];
    await mouse(cdp, { type: "mouseWheel", x, y, deltaX: 0, deltaY: step.wheel });
  } else if (step.move !== undefined) {
    await hover(cdp, step.move[0], step.move[1]);
  } else if (step.out) {
    await mouse(cdp, { type: "mouseMoved", x: 1, y: 899 });
  } else if (step.eval !== undefined) {
    const value = await cdp.eval(step.eval).catch((e) => `exception : ${e.message}`);
    if (value === false) return false;
  }
  await sleep(step.wait ?? (step.hover !== undefined ? 700 : 450));
  return true;
}

/** Remet la page au repos entre deux états : pointeur dehors, Échap, haut de page. */
export async function rest(cdp) {
  await mouse(cdp, { type: "mouseMoved", x: 1, y: 899 });
  await key(cdp, "Escape");
  await sleep(150);
  await cdp.eval("(() => { (document.scrollingElement ?? document.documentElement).scrollTo(0, 0); document.activeElement?.blur?.(); return true; })()").catch(() => null);
  await sleep(250);
}
