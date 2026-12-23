#!/usr/bin/env node
// Reçoit le relevé du banc de la porte du moteur (`apps/mobile/src/core/coreBench.ts`) et l'affiche.
//
//   node apps/mobile/scripts/core-bench-sink.mjs [port=3951] [fichier.jsonl]
//
// Sort après le premier relevé reçu. L'émulateur Android joint le Mac par 10.0.2.2.
import { appendFileSync } from "node:fs";
import { createServer } from "node:http";

const port = Number(process.argv[2] ?? 3951);
const file = process.argv[3];

const server = createServer((request, response) => {
  let body = "";
  request.on("data", (chunk) => (body += chunk));
  request.on("end", () => {
    response.end("ok");
    if (request.method !== "POST") return;
    if (file) appendFileSync(file, `${body}\n`);
    const { rows = [], ...context } = JSON.parse(body);
    console.log(JSON.stringify(context, null, 1));
    console.table(rows);
    server.close();
    process.exit(context.error ? 1 : 0);
  });
});
server.listen(port, "0.0.0.0", () => console.log(`banc de la porte : j'attends un relevé sur le port ${port}`));
