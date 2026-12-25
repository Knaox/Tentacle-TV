// Lance un script shell du bureau depuis pnpm, sur les trois systèmes :
//
//   node apps/desktop/tools/sh.mjs <sh|bash> <script> [arguments…]
//
// Pourquoi : sous Windows, pnpm passe par cmd.exe, et Git pour Windows ne met que `git` dans le
// PATH — `sh` y est introuvable (vécu le 25/12), et `bash` peut y être celui de WSL, un autre
// système, sans notre chaîne Rust. On prend donc le shell de Git, trouvé à partir de `git`.
// Ailleurs : le `sh` ou le `bash` du système, comme avant.
import { spawn, spawnSync } from "node:child_process";
import { existsSync } from "node:fs";
import { join } from "node:path";
import process from "node:process";

/** Le shell de Git pour Windows (`<Git>/bin/<nom>.exe`, qui pose lui-même son PATH), ou null. */
function gitShell(name) {
  const roots = [];
  // `<Git>/mingw64/libexec/git-core` (ou clangarm64) : la racine est trois dossiers plus haut.
  const git = spawnSync("git", ["--exec-path"], { encoding: "utf8", windowsHide: true });
  if (git.status === 0) roots.push(join(git.stdout.trim(), "..", "..", ".."));
  for (const base of [process.env.ProgramFiles, process.env.LOCALAPPDATA && join(process.env.LOCALAPPDATA, "Programs")]) {
    if (base) roots.push(join(base, "Git"));
  }
  return roots.map((root) => join(root, "bin", `${name}.exe`)).find((path) => existsSync(path)) ?? null;
}

const [name, script, ...args] = process.argv.slice(2);
if (!["sh", "bash"].includes(name) || !script) {
  console.error("usage : node apps/desktop/tools/sh.mjs <sh|bash> <script> [arguments…]");
  process.exit(2);
}

const shell = process.platform === "win32" ? gitShell(name) : name;
if (!shell) {
  console.error("Git pour Windows introuvable : son shell lance ce script (winget install Git.Git), puis relance.");
  process.exit(3);
}

const child = spawn(shell, [script, ...args], { stdio: "inherit" });
// Ctrl-C va à tout le groupe : le script s'arrête de lui-même, on attend son code de sortie.
process.on("SIGINT", () => {});
process.on("SIGTERM", () => child.kill("SIGTERM"));
child.on("error", (error) => {
  console.error(`${shell} ne se lance pas : ${error.message}`);
  process.exit(3);
});
child.on("exit", (code, signal) => process.exit(code ?? (signal === "SIGINT" ? 130 : 1)));
