import { createHash } from "crypto";
import type { FastifyReply, FastifyRequest } from "fastify";
import { VIEW_REQUEST_HEADER } from "./views";

/**
 * LA RÉPONSE CONDITIONNELLE des vues d'extension. Une app relit la vue qu'elle
 * montre toutes les 10 à 60 s, et la plupart de ces relectures ne changent
 * rien : le serveur donne une empreinte (`ETag`) à chaque vue, et répond 304,
 * sans corps, à qui lui redit la même (`If-None-Match`). L'app n'a alors rien
 * à recevoir, rien à lire, rien à redessiner.
 *
 * Seules les requêtes de vue (`X-Tentacle-View`) en GET : rien ne change pour
 * les autres. Une extension qui pose déjà son empreinte la garde ; un corps en
 * FLUX (le relais d'une extension isolée) n'est pas regardé — il n'est jamais
 * mis en mémoire pour ça, et l'invité peut répondre 304 de lui-même, les deux
 * en-têtes traversent le relais.
 *
 * Empreinte FAIBLE (`W/`) : la réponse part ensuite compressée.
 */
export function viewEtag(body: string | Buffer): string {
  return `W/"${createHash("sha1").update(body).digest("base64url")}"`;
}

/** L'empreinte redite est-elle celle-ci ? (`If-None-Match` : une liste, ou `*` ; comparaison faible.) */
export function matchesEtag(header: string | string[] | undefined, etag: string): boolean {
  const bare = (value: string) => value.trim().replace(/^W\//, "");
  const said = (Array.isArray(header) ? header.join(",") : (header ?? "")).split(",").map(bare).filter(Boolean);
  return said.includes("*") || said.includes(bare(etag));
}

export async function viewConditional(request: FastifyRequest, reply: FastifyReply, payload: unknown): Promise<unknown> {
  if (request.method !== "GET" || reply.statusCode !== 200 || request.headers[VIEW_REQUEST_HEADER] === undefined) return payload;
  const given = reply.getHeader("etag");
  let etag = typeof given === "string" ? given : null;
  if (!etag) {
    if (typeof payload !== "string" && !Buffer.isBuffer(payload)) return payload;
    etag = viewEtag(payload);
    reply.header("etag", etag);
  }
  if (!matchesEtag(request.headers["if-none-match"], etag)) return payload;
  // Un corps en flux abandonné ici se ferme : rien ne reste en l'air.
  (payload as { destroy?: () => void } | null)?.destroy?.();
  reply.code(304).removeHeader("content-length").removeHeader("content-type");
  return null;
}
