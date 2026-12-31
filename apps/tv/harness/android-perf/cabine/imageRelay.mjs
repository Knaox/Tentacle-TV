// Le relais d'images, seul dans son processus (gardé d'un passage à l'autre).
import path from "node:path";
import { CACHE } from "../lib/benchSetup.mjs";
import { startImageProxy } from "../lib/imageProxy.mjs";

const { server, stats } = await startImageProxy({
  port: Number(process.env.PERF_PORT),
  target: Number(process.env.PERF_BACKEND_PORT),
  cacheDir: path.join(CACHE, "images"),
  log: console.log,
});
// Un relais qui tourne des heures ne garde que ses dernières images servies.
setInterval(() => stats.log.splice(0, Math.max(0, stats.log.length - 4000)), 60_000).unref();
server.on("error", (error) => {
  console.error(error.message);
  process.exit(1);
});
