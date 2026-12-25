/**
 * Une vue relue sans changement ne traverse pas deux fois : 304 à qui redit
 * son empreinte, et rien de neuf pour les autres requêtes.
 */

import compress from "@fastify/compress";
import Fastify from "fastify";
import { Readable } from "stream";
import { describe, expect, it } from "vitest";

import { matchesEtag, viewConditional } from "./viewConditional";

const VIEW = { "x-tentacle-view": "sillon" };

async function server() {
  const app = Fastify();
  await app.register(compress, { threshold: 1024 });
  app.addHook("onSend", viewConditional);
  let title = "Demandes";
  app.get("/api/plugins/sillon/views/requests", async () => ({ title, body: "x".repeat(4000) }));
  app.get("/api/plugins/sillon/views/own", async (_request, reply) => reply.header("etag", '"v7"').send({ title }));
  app.get("/api/plugins/sillon/views/flux", async (_request, reply) => reply.type("application/json").send(Readable.from(['{"title":"flux"}'])));
  app.get("/api/plugins/sillon/views/perdue", async (_request, reply) => reply.status(404).send({ error: "x" }));
  app.post("/api/plugins/sillon/agir", async () => ({ ok: true }));
  await app.ready();
  return { app, rename: (next: string) => { title = next; } };
}

describe("la réponse conditionnelle d'une vue", () => {
  it("répond 304, sans corps, tant que la vue n'a pas changé", async () => {
    const { app, rename } = await server();
    const url = "/api/plugins/sillon/views/requests";
    const first = await app.inject({ url, headers: VIEW });
    const etag = String(first.headers.etag);
    expect(first.statusCode).toBe(200);
    expect(etag).toMatch(/^W\/"/);
    const again = await app.inject({ url, headers: { ...VIEW, "if-none-match": etag } });
    expect([again.statusCode, again.body]).toEqual([304, ""]);
    rename("Demandes (1)");
    const changed = await app.inject({ url, headers: { ...VIEW, "if-none-match": etag } });
    expect(changed.statusCode).toBe(200);
    expect(changed.json().title).toBe("Demandes (1)");
    await app.close();
  });

  it("vaut aussi pour une réponse compressée", async () => {
    const { app } = await server();
    const headers = { ...VIEW, "accept-encoding": "gzip" };
    const first = await app.inject({ url: "/api/plugins/sillon/views/requests", headers });
    expect(first.headers["content-encoding"]).toBe("gzip");
    const again = await app.inject({ url: "/api/plugins/sillon/views/requests", headers: { ...headers, "if-none-match": String(first.headers.etag) } });
    expect([again.statusCode, again.rawPayload.length]).toEqual([304, 0]);
    await app.close();
  });

  it("garde l'empreinte que l'extension pose elle-même", async () => {
    const { app } = await server();
    const url = "/api/plugins/sillon/views/own";
    expect((await app.inject({ url, headers: VIEW })).headers.etag).toBe('"v7"');
    expect((await app.inject({ url, headers: { ...VIEW, "if-none-match": '"v7"' } })).statusCode).toBe(304);
    await app.close();
  });

  it("laisse passer un flux, un refus, un geste, et toute requête qui n'est pas d'une vue", async () => {
    const { app } = await server();
    const flux = await app.inject({ url: "/api/plugins/sillon/views/flux", headers: VIEW });
    expect([flux.json().title, flux.headers.etag]).toEqual(["flux", undefined]);
    const lost = await app.inject({ url: "/api/plugins/sillon/views/perdue", headers: { ...VIEW, "if-none-match": "*" } });
    expect([lost.statusCode, lost.headers.etag]).toEqual([404, undefined]);
    const act = await app.inject({ method: "POST", url: "/api/plugins/sillon/agir", headers: VIEW });
    expect(act.headers.etag).toBeUndefined();
    const plain = await app.inject({ url: "/api/plugins/sillon/views/requests", headers: { "if-none-match": "*" } });
    expect([plain.statusCode, plain.headers.etag]).toEqual([200, undefined]);
    await app.close();
  });

  it("lit une liste d'empreintes, faibles ou fortes", () => {
    expect(matchesEtag('"a", W/"b"', 'W/"b"')).toBe(true);
    expect(matchesEtag('"b"', 'W/"b"')).toBe(true);
    expect(matchesEtag('W/"c"', 'W/"b"')).toBe(false);
    expect(matchesEtag(undefined, 'W/"b"')).toBe(false);
  });
});
