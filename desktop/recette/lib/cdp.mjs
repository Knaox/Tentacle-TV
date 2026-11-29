// Client CDP minimal (WebSocket natif de Node ≥ 22) — recopié de `ui/bench/lib/cdp.mjs` pour que la recette du
// bureau GPUI ne dépende pas de `ui/` (qui partira).
export const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

/** La première page d'un DevTools (CEF ou Chrome sans tête). */
export async function pageTarget(port) {
  const list = await (await fetch(`http://127.0.0.1:${port}/json/list`)).json();
  const page = list.find((t) => t.type === "page");
  if (!page) throw new Error(`aucune page sur le DevTools ${port}`);
  return page;
}

export class Cdp {
  static async connect(wsUrl) {
    const ws = new WebSocket(wsUrl);
    await new Promise((resolve, reject) => {
      ws.addEventListener("open", resolve, { once: true });
      ws.addEventListener("error", reject, { once: true });
    });
    return new Cdp(ws);
  }

  constructor(ws) {
    this.ws = ws;
    this.nextId = 1;
    this.pending = new Map();
    this.handlers = new Map();
    ws.addEventListener("message", (msg) => {
      const data = JSON.parse(String(msg.data));
      if (data.id !== undefined) {
        const p = this.pending.get(data.id);
        this.pending.delete(data.id);
        if (data.error) p?.reject(new Error(`${data.error.message} (${data.error.code})`));
        else p?.resolve(data.result);
        return;
      }
      // `sessionId` : l'évènement vient d'une cible attachée (un Worker, en mode `flatten`).
      for (const cb of this.handlers.get(data.method) ?? []) cb(data.params, data.sessionId);
    });
  }

  send(method, params = {}, sessionId = undefined) {
    const id = this.nextId++;
    this.ws.send(JSON.stringify({ id, method, params, ...(sessionId ? { sessionId } : {}) }));
    return new Promise((resolve, reject) => this.pending.set(id, { resolve, reject }));
  }

  on(method, cb) {
    if (!this.handlers.has(method)) this.handlers.set(method, []);
    this.handlers.get(method).push(cb);
  }

  /** Évalue une expression dans la page ; rend sa valeur (promesses attendues). */
  async eval(expression) {
    const r = await this.send("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true });
    if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description ?? r.exceptionDetails.text);
    return r.result.value;
  }

  close() {
    this.ws.close();
  }
}

/** La page par CDP, dès que DevTools répond. */
export async function connectPage(port, timeoutMs = 30000) {
  const end = Date.now() + timeoutMs;
  while (Date.now() < end) {
    try {
      return await Cdp.connect((await pageTarget(port)).webSocketDebuggerUrl);
    } catch {
      await sleep(150);
    }
  }
  throw new Error(`DevTools ${port} muet après ${timeoutMs} ms`);
}

/** Ferme le navigateur par CDP (le stockage de Chromium s'écrit à la fermeture), puis tue par PID. */
export async function closeBrowser(child, port) {
  try {
    const v = await (await fetch(`http://127.0.0.1:${port}/json/version`)).json();
    const browser = await Cdp.connect(v.webSocketDebuggerUrl);
    browser.send("Browser.close").catch(() => {});
  } catch {}
  for (let i = 0; i < 40 && child.exitCode === null; i++) await sleep(250);
  if (child.exitCode === null) child.kill("SIGKILL");
}
