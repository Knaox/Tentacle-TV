#!/usr/bin/env node
/**
 * Le focus suit le titre quand une liste change d'ordre (`scenarios/titles.tsx`) :
 * les vrais crochets de l'app, sans simulateur. Une minute de trop, et OK lit un
 * autre film.
 *
 *   node apps/tv/harness/focus-trace/titles.mjs
 */
import { execFileSync } from "node:child_process";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { build } from "esbuild";

const HERE = dirname(fileURLToPath(import.meta.url));
const REPO = execFileSync("git", ["rev-parse", "--show-toplevel"], { cwd: HERE, encoding: "utf8" }).trim();
const WEB_MODULES = join(REPO, "apps/web/node_modules");
const src = join(REPO, "apps/tv/src");
const outfile = join(HERE, "out/titles.mjs");

await build({
  entryPoints: [join(HERE, "titles.tsx")],
  outfile,
  bundle: true,
  platform: "node",
  format: "esm",
  jsx: "automatic",
  logLevel: "error",
  resolveExtensions: [".ios.tsx", ".ios.ts", ".tsx", ".ts", ".mjs", ".js", ".json"],
  nodePaths: [join(REPO, "node_modules")],
  plugins: [{ name: "rail-stub", setup: (b) => b.onResolve({ filter: /\/useRailState$/ }, () => ({ path: join(HERE, "stubs/others.ts") })) }],
  alias: {
    "@bench/focusStore": join(src, "platform/tvos/focus/focusStore.ts"),
    "@bench/titlePage": join(HERE, "adapters/titlePage.ts"),
    "@tentacle-tv/tv-core": join(REPO, "packages/tv-core/src"),
    "@tentacle-tv/shared": join(REPO, "packages/shared/src"),
    "@tentacle-tv/theme": join(REPO, "packages/theme/src"),
    "react-native": join(HERE, "stubs/react-native.tsx"),
    "@react-navigation/native": join(HERE, "stubs/others.ts"),
    "react-native-reanimated": join(HERE, "stubs/others.ts"),
    react: join(WEB_MODULES, "react"),
    "react-dom": join(WEB_MODULES, "react-dom"),
  },
  banner: { js: "import { createRequire as __createRequire } from 'module'; const require = __createRequire(import.meta.url);" },
});
const { played, failures } = JSON.parse(execFileSync(process.execPath, [outfile], { encoding: "utf8", maxBuffer: 1 << 26 }));
for (const { essai, attendu, obtenu } of failures) console.log(`✗ ${essai} : attendu ${attendu}, obtenu ${JSON.stringify(obtenu)}`);
console.log(failures.length ? `${failures.length} essai(s) sur ${played} en échec` : `✓ ${played} essais : le focus suit le titre`);
process.exit(failures.length ? 1 : 0);
