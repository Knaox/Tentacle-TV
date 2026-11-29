// Le relevé d'une page en TEXTE lisible (session `recette`, vague 4) : une ligne par nœud, indentée —
// balise, classes, cadre en points `[x,y l×h]`, texte, attributs utiles, puis ses styles `{…}`. C'est le
// fichier qu'une session d'écran lit et cherche (`grep`) ; le `.dom.json` à côté porte la même chose en arbre.

const SHORT = { "background-color": "bg", "background-image": "bg-img", "font-family": "font", "font-size": "size",
  "font-weight": "weight", "line-height": "lh", "letter-spacing": "ls", "border-top-left-radius": "r-tl",
  "border-top-right-radius": "r-tr", "border-bottom-right-radius": "r-br", "border-bottom-left-radius": "r-bl",
  "box-shadow": "shadow", "transition-property": "tr-prop", "transition-duration": "tr-dur",
  "transition-timing-function": "tr-ease", "transition-delay": "tr-delay", "animation-name": "anim",
  "animation-duration": "anim-dur", "animation-timing-function": "anim-ease", "animation-iteration-count": "anim-iter",
  "padding-top": "pt", "padding-right": "pr", "padding-bottom": "pb", "padding-left": "pl", "margin-top": "mt",
  "margin-right": "mr", "margin-bottom": "mb", "margin-left": "ml" };

/** Les quatre rayons, bordures et marges identiques se disent une fois. */
function fold(style) {
  const s = { ...style };
  const same = (keys, name) => {
    if (keys.every((k) => s[k] !== undefined) && keys.every((k) => s[k] === s[keys[0]])) {
      s[name] = s[keys[0]];
      for (const k of keys) delete s[k];
    }
  };
  same(["border-top-left-radius", "border-top-right-radius", "border-bottom-right-radius", "border-bottom-left-radius"], "radius");
  same(["border-top-width", "border-right-width", "border-bottom-width", "border-left-width"], "border-width");
  same(["border-top-color", "border-right-color", "border-bottom-color", "border-left-color"], "border-color");
  same(["padding-top", "padding-right", "padding-bottom", "padding-left"], "padding");
  if (s["overflow-x"] !== undefined && s["overflow-x"] === s["overflow-y"]) {
    s.overflow = s["overflow-x"];
    delete s["overflow-x"];
    delete s["overflow-y"];
  }
  return s;
}

const styleText = (style) => Object.entries(fold(style)).map(([k, v]) => `${SHORT[k] ?? k}: ${v}`).join("; ");

function line(node, depth) {
  const pad = "  ".repeat(depth);
  const [x, y, w, h] = node.r;
  const cls = node.c ? `.${String(node.c).trim().split(/\s+/).join(".")}` : "";
  const attrs = node.a ? ` ${Object.entries(node.a).map(([k, v]) => `${k}=${JSON.stringify(v)}`).join(" ")}` : "";
  const text = node.x ? ` "${node.x}"` : "";
  const natural = node.natural ? ` naturel=${node.natural.join("×")}` : "";
  const scroll = node.scroll ? ` défile=${node.scroll.join(",")}` : "";
  const out = [`${pad}${node.t}${cls} [${x},${y} ${w}×${h}]${text}${attrs}${natural}${scroll}`];
  const style = styleText(node.s ?? {});
  if (style) out.push(`${pad}  { ${style} }`);
  if (node.before) out.push(`${pad}  ::before { ${styleText(node.before)} }`);
  if (node.after) out.push(`${pad}  ::after { ${styleText(node.after)} }`);
  if (node.svg) out.push(`${pad}  svg: ${node.svg}`);
  return out;
}

/** L'arbre entier en texte. */
export function outline(dump) {
  const out = [`# ${dump.meta.url} — fenêtre ${dump.meta.viewport.join(" × ")} pt, page ${dump.meta.page.join(" × ")}, défilement ${dump.meta.scroll.join(",")}, ${dump.meta.nodes} nœuds${dump.meta.truncated ? " (TRONQUÉ)" : ""}`,
    `# <html> : thème ${dump.meta.html.theme}, verre ${dump.meta.html.liquidGlass}, fond ${dump.meta.html.background} ; cadres [x,y largeur×hauteur] en points, origine en haut à gauche de la PAGE`];
  if (dump.meta.animationsRunning?.length) {
    out.push("# animations en cours : " + dump.meta.animationsRunning.map((a) => `${a.name} ${a.duration} ms ${a.easing}${a.iterations === Infinity || a.iterations === null ? " ∞" : ""} → ${a.target}`).join(" | "));
  }
  const walk = (node, depth) => {
    out.push(...line(node, depth));
    for (const kid of node.k ?? []) walk(kid, depth + 1);
  };
  if (dump.tree) walk(dump.tree, 0);
  return out.join("\n") + "\n";
}

/** L'inventaire des contrôles en Markdown : boutons, liens, champs, rôles, infobulles. */
export function controlsText(dump, heading) {
  const out = [`# ${heading}`, ""];
  const table = (title, rows, cols) => {
    if (!rows?.length) return;
    out.push(`## ${title} (${rows.length})`, "", `| ${cols.join(" | ")} |`, `|${cols.map(() => "---").join("|")}|`);
    for (const row of rows) out.push(`| ${cols.map((c) => (c === "cadre" ? row.r.join(", ") : String(row[c] ?? "").replaceAll("|", "\\|"))).join(" | ")} |`);
    out.push("");
  };
  const c = dump.controls;
  table("Boutons", c.buttons, ["label", "title", "aria-label", "role", "aria-haspopup", "aria-expanded", "disabled", "cadre"]);
  table("Liens", c.links, ["label", "href", "title", "aria-label", "cadre"]);
  table("Champs", c.fields, ["tag", "type", "placeholder", "aria-label", "label", "cadre"]);
  table("Rôles (onglets, interrupteurs, menus, dialogues…)", c.roles, ["role", "label", "aria-checked", "aria-selected", "aria-expanded", "cadre"]);
  table("Infobulles et libellés accessibles (`title` = bulle native au survol)", c.tooltips, ["tag", "title", "aria-label", "label", "cadre"]);
  table("Titres", c.headings, ["tag", "label", "cadre"]);
  return out.join("\n");
}
