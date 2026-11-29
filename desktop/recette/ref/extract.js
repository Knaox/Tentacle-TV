// Relevé d'une page de la RÉFÉRENCE (app CEF figée ou ancien web), joué DANS la page par CDP (session
// `recette`, vague 4). Rend un arbre compact, exploitable pour un portage au pixel : cadres en points, texte,
// classes, styles calculés UTILES (seulement ce qui s'écarte de la valeur initiale ou, pour une propriété
// héritée, de celle du parent), pseudo-éléments, et l'inventaire des contrôles (boutons, liens, champs,
// rôles, `title`, `aria-label`). Aucun jeton ne sort : les paramètres d'adresse sensibles sont caviardés.
(() => {
  const INHERITED = ["color", "font-family", "font-size", "font-weight", "font-style", "line-height", "letter-spacing",
    "text-transform", "text-align", "white-space", "cursor", "font-variation-settings", "font-feature-settings",
    "visibility", "pointer-events", "word-spacing", "text-shadow", "fill", "stroke"];
  const OWN = ["display", "position", "top", "right", "bottom", "left", "z-index", "box-sizing", "flex-direction",
    "flex-wrap", "flex-grow", "flex-shrink", "flex-basis", "justify-content", "align-items", "align-self", "gap",
    "grid-template-columns", "grid-template-rows", "padding-top", "padding-right", "padding-bottom", "padding-left",
    "margin-top", "margin-right", "margin-bottom", "margin-left", "min-width", "max-width", "min-height", "max-height",
    "overflow-x", "overflow-y", "border-top-width", "border-right-width", "border-bottom-width", "border-left-width",
    "border-top-color", "border-right-color", "border-bottom-color", "border-left-color", "border-top-style",
    "border-top-left-radius", "border-top-right-radius", "border-bottom-right-radius", "border-bottom-left-radius",
    "background-color", "background-image", "background-size", "background-position", "background-clip", "box-shadow",
    "opacity", "backdrop-filter", "filter", "transform", "transform-origin", "mix-blend-mode", "mask-image",
    "outline-style", "outline-width", "outline-color", "outline-offset", "text-decoration-line", "text-overflow",
    "-webkit-line-clamp", "object-fit", "object-position", "aspect-ratio", "stroke-width", "will-change", "isolation",
    "transition-property", "transition-duration", "transition-timing-function", "transition-delay", "animation-name",
    "animation-duration", "animation-timing-function", "animation-delay", "animation-iteration-count",
    "animation-direction", "animation-fill-mode", "scroll-snap-type", "scroll-snap-align", "vertical-align", "content"];
  // Les valeurs initiales : un élément neutre, `all: initial`, posé le temps de la lecture.
  const probe = document.createElement("tentacle-ref-probe");
  probe.style.cssText = "all: initial; position: absolute; left: -9999px;";
  document.documentElement.appendChild(probe);
  const initial = {};
  const probeStyle = getComputedStyle(probe);
  for (const p of OWN) initial[p] = probeStyle.getPropertyValue(p);
  initial.position = "static";
  initial.left = "auto";
  initial.display = "inline";
  probe.remove();
  const SKIP_WHEN = { "transition-property": "all", "transition-duration": "0s", "transition-delay": "0s",
    "transition-timing-function": "ease", "animation-duration": "0s", "animation-delay": "0s",
    "animation-timing-function": "ease", "animation-iteration-count": "1", "animation-direction": "normal",
    "animation-fill-mode": "none", "transform-origin": null, "border-top-style": "none", "content": "normal" };
  const scrub = (s) => String(s ?? "").replace(/((?:api_key|token|access_token|ApiKey|X-Emby-Token)=)[^&"')\s]+/gi, "$1…");
  const round = (v) => Math.round(v * 10) / 10;

  function styleOf(cs, parentCs, isRoot) {
    const out = {};
    for (const p of INHERITED) {
      const v = cs.getPropertyValue(p);
      if (isRoot || !parentCs || parentCs.getPropertyValue(p) !== v) out[p] = v;
    }
    const hasTransition = cs.getPropertyValue("transition-duration") !== "0s" || cs.getPropertyValue("transition-delay") !== "0s";
    const hasAnimation = cs.getPropertyValue("animation-name") !== "none";
    const hasBorder = ["top", "right", "bottom", "left"].some((s) => cs.getPropertyValue(`border-${s}-width`) !== "0px");
    const hasOutline = cs.getPropertyValue("outline-style") !== "none";
    for (const p of OWN) {
      const v = cs.getPropertyValue(p);
      if (v === "" || v === initial[p]) continue;
      if (p.startsWith("transition-") && !hasTransition) continue;
      if (p.startsWith("animation-") && !hasAnimation) continue;
      if (p.startsWith("border-") && p.endsWith("-color") && !hasBorder) continue;
      if (p.startsWith("outline-") && !hasOutline) continue;
      if (p === "transform-origin" && cs.getPropertyValue("transform") === "none") continue;
      if (p in SKIP_WHEN && SKIP_WHEN[p] === v) continue;
      if ((p === "top" || p === "right" || p === "bottom" || p === "left") && cs.getPropertyValue("position") === "static") continue;
      out[p] = p === "background-image" || p === "mask-image" ? scrub(v).slice(0, 700) : v;
    }
    return out;
  }

  function pseudo(el, which, ownerCs) {
    const cs = getComputedStyle(el, which);
    const content = cs.getPropertyValue("content");
    if (!content || content === "none" || content === "normal") return null;
    const style = styleOf(cs, ownerCs, false);
    for (const p of ["width", "height", "inset"]) style[p] = cs.getPropertyValue(p);
    return style;
  }

  const ATTRS = ["id", "role", "aria-label", "aria-expanded", "aria-selected", "aria-checked", "aria-pressed",
    "aria-current", "aria-haspopup", "aria-hidden", "aria-disabled", "title", "href", "type", "placeholder", "name",
    "alt", "for", "tabindex", "disabled", "value", "data-state", "data-lg-tone", "data-liquid-glass", "data-theme",
    "data-setting", "data-testid", "viewBox", "draggable", "loading"];
  let count = 0;
  const LIMIT = 7000;
  function walk(el, parentCs, depth) {
    if (count >= LIMIT) return null;
    const tag = el.tagName.toLowerCase();
    if (["script", "style", "link", "meta", "noscript", "template", "tentacle-ref-probe"].includes(tag)) return null;
    const cs = getComputedStyle(el);
    if (cs.display === "none") return null;
    const r = el.getBoundingClientRect();
    count++;
    const node = { t: tag, r: [round(r.x + scrollX), round(r.y + scrollY), round(r.width), round(r.height)] };
    const cls = typeof el.className === "string" ? el.className : el.getAttribute("class");
    if (cls) node.c = cls;
    for (const a of ATTRS) {
      const v = el.getAttribute(a);
      if (v !== null && v !== "") (node.a ??= {})[a] = scrub(v).slice(0, 300);
    }
    if (tag === "img" || tag === "video" || tag === "source" || tag === "iframe") (node.a ??= {}).src = scrub(el.currentSrc || el.getAttribute("src") || "").slice(0, 300);
    if (tag === "img") node.natural = [el.naturalWidth, el.naturalHeight];
    const text = [...el.childNodes].filter((n) => n.nodeType === 3).map((n) => n.textContent).join(" ").replace(/\s+/g, " ").trim();
    if (text) node.x = text.slice(0, 400);
    node.s = styleOf(cs, parentCs, depth === 0);
    const before = pseudo(el, "::before", cs);
    const after = pseudo(el, "::after", cs);
    if (before) node.before = before;
    if (after) node.after = after;
    if (el.scrollHeight > el.clientHeight + 1 && /auto|scroll/.test(cs.overflowY)) node.scroll = [el.scrollWidth, el.scrollHeight, el.scrollLeft, el.scrollTop];
    if (tag === "svg") {
      // Une icône : son dessin entier s'il est court, sinon ses premiers tracés — on ne descend pas dedans.
      node.svg = el.innerHTML.replace(/\s+/g, " ").slice(0, 1600);
      return node;
    }
    const kids = [];
    for (const child of el.children) {
      const k = walk(child, cs, depth + 1);
      if (k) kids.push(k);
    }
    if (el.shadowRoot) for (const child of el.shadowRoot.children) { const k = walk(child, cs, depth + 1); if (k) kids.push(k); }
    if (kids.length) node.k = kids;
    return node;
  }

  // L'inventaire des contrôles : ce qu'on peut actionner ou lire au survol, avec son cadre.
  const label = (e) => (e.innerText || e.getAttribute("aria-label") || e.getAttribute("placeholder") || e.getAttribute("title") || e.value || "").replace(/\s+/g, " ").trim().slice(0, 100);
  const visible = (e) => { const r = e.getBoundingClientRect(); return r.width > 0 && r.height > 0 && getComputedStyle(e).visibility !== "hidden"; };
  const entry = (e) => {
    const r = e.getBoundingClientRect();
    const out = { tag: e.tagName.toLowerCase(), label: label(e), r: [round(r.x + scrollX), round(r.y + scrollY), round(r.width), round(r.height)] };
    for (const a of ["title", "aria-label", "role", "href", "type", "placeholder", "aria-keyshortcuts", "accesskey", "disabled", "aria-expanded", "aria-checked", "aria-selected", "aria-haspopup"]) {
      const v = e.getAttribute(a);
      if (v !== null) out[a] = scrub(v).slice(0, 200);
    }
    return out;
  };
  const pick = (sel) => [...document.querySelectorAll(sel)].filter(visible).map(entry);
  const controls = {
    buttons: pick("button, [role=button]"),
    links: pick("a[href]"),
    fields: pick("input:not([type=hidden]), select, textarea, [contenteditable=true]"),
    roles: pick("[role=tab], [role=switch], [role=radio], [role=checkbox], [role=menuitem], [role=menuitemradio], [role=option], [role=slider], [role=dialog], [role=menu], [role=listbox], [role=tooltip], [role=alert], [role=status]"),
    tooltips: pick("[title], [aria-label], [data-tooltip], [aria-describedby]").map((e) => ({ tag: e.tag, title: e.title ?? null, "aria-label": e["aria-label"] ?? null, label: e.label, r: e.r })),
    headings: pick("h1, h2, h3, h4").map((e) => ({ tag: e.tag, label: e.label, r: e.r })),
  };
  const root = getComputedStyle(document.documentElement);
  const tree = walk(document.body, null, 0);
  return JSON.stringify({
    meta: {
      url: scrub(location.pathname + location.search + location.hash), title: document.title, viewport: [innerWidth, innerHeight],
      scroll: [round(scrollX), round(scrollY)], page: [document.documentElement.scrollWidth, document.documentElement.scrollHeight],
      dpr: devicePixelRatio, nodes: count, truncated: count >= LIMIT,
      html: { class: document.documentElement.className, theme: document.documentElement.dataset.theme ?? null,
        liquidGlass: document.documentElement.dataset.liquidGlass ?? null, lang: document.documentElement.lang,
        colorScheme: root.getPropertyValue("color-scheme"), background: root.getPropertyValue("background-color") },
      focused: document.activeElement && document.activeElement !== document.body ? label(document.activeElement) || document.activeElement.tagName : null,
      animationsRunning: document.getAnimations().slice(0, 60).map((a) => ({ name: a.animationName ?? a.transitionProperty ?? a.id ?? "waapi",
        state: a.playState, duration: a.effect?.getTiming?.().duration, easing: a.effect?.getTiming?.().easing, iterations: a.effect?.getTiming?.().iterations,
        target: a.effect?.target ? (a.effect.target.tagName.toLowerCase() + "." + String(a.effect.target.className?.baseVal ?? a.effect.target.className ?? "").split(" ").slice(0, 3).join(".")) : null })),
    },
    controls, tree,
  });
})()
