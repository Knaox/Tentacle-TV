// L'APK d'un worktree, sans Gradle tant que son code NATIF est celui de la
// base : on remplace le JavaScript dans une APK Release déjà construite, on
// aligne, on signe (clé de débogage). Le natif change (Kotlin, manifeste,
// patchs, version d'un module) : une APK est construite, gardée par empreinte.
import { execFileSync, spawn } from "node:child_process";
import crypto from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import { instrument, saveNames } from "./moduleTrace.mjs";
import { ROOT, SDK } from "./paths.mjs";

const NATIVES = path.join(ROOT, "natif");
const KEPT_NATIVES = 5;
const tools = () => path.join(SDK, "build-tools", fs.readdirSync(path.join(SDK, "build-tools")).sort().at(-1));
const git = (cwd, ...args) => execFileSync("git", ["-C", cwd, ...args], { encoding: "utf8", maxBuffer: 64 << 20 });
const sha = (value) => crypto.createHash("sha256").update(value).digest("hex").slice(0, 12);

const run = (command, args, options = {}) =>
  new Promise((resolve, reject) => {
    const out = [];
    const child = spawn(command, args, { stdio: ["ignore", "pipe", "pipe"], ...options });
    child.stdout.on("data", (chunk) => out.push(chunk));
    child.stderr.on("data", (chunk) => out.push(chunk));
    child.on("error", reject);
    child.on("close", (code) => {
      const text = Buffer.concat(out).toString("utf8").replace(/\u001b\[[0-9;]*m/g, "");
      if (code === 0) resolve(text);
      else reject(new Error(`${path.basename(command)} ${args[0]} (code ${code}) :\n${text.slice(-3000)}`));
    });
  });

/** Ce qui entre dans la partie native : fichiers suivis et nouveaux, plus les bibliothèques posées hors git (`jniLibs`). */
function nativeFiles(worktree) {
  const roots = ["apps/tv/android", "patches", "packages/brand-intro-native", "packages/core-native", "apps/tv/package.json", "apps/tv/assets/sound"].filter((p) => fs.existsSync(path.join(worktree, p)));
  const listed = git(worktree, "ls-files", "-co", "--exclude-standard", "-z", "--", ...roots).split("\0").filter(Boolean);
  const libs = [];
  const walk = (dir) => {
    for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
      if (entry.name === "build" || entry.name === "node_modules" || entry.name === ".gradle") continue;
      const full = path.join(dir, entry.name);
      if (entry.isDirectory()) walk(full);
      else if (entry.name.endsWith(".so") || entry.name.endsWith(".aar")) libs.push(path.relative(worktree, full));
    }
  };
  for (const root of roots) if (fs.statSync(path.join(worktree, root)).isDirectory()) walk(path.join(worktree, root));
  return [...new Set([...listed, ...libs])].filter((f) => !/(^|\/)(ios|tvos|test|__tests__)\/|\.(md|tsx?|podspec)$/.test(f)).sort();
}

/** L'empreinte du natif : le contenu des fichiers, et les seules dépendances du paquet TV. */
export function nativeHash(worktree) {
  const hash = crypto.createHash("sha256");
  for (const file of nativeFiles(worktree)) {
    const full = path.join(worktree, file);
    if (!fs.existsSync(full) || !fs.statSync(full).isFile()) continue;
    hash.update(`${file}\0`);
    hash.update(file === "apps/tv/package.json" ? JSON.stringify(JSON.parse(fs.readFileSync(full, "utf8")).dependencies) : fs.readFileSync(full));
  }
  return hash.digest("hex").slice(0, 12);
}

/** Range une paire d'APK (release, debug) sous l'empreinte du natif. */
export function storeNative(hash, release, debug, from) {
  const dir = path.join(NATIVES, hash);
  fs.mkdirSync(dir, { recursive: true });
  fs.copyFileSync(release, path.join(dir, "release.apk"), fs.constants.COPYFILE_FICLONE);
  fs.copyFileSync(debug, path.join(dir, "debug.apk"), fs.constants.COPYFILE_FICLONE);
  fs.writeFileSync(path.join(dir, "origine"), `${from}\n`);
  // Les plus anciennes partent, jamais celle qu'on vient de ranger.
  const old = fs.readdirSync(NATIVES).map((name) => path.join(NATIVES, name)).sort((a, b) => fs.statSync(b).mtimeMs - fs.statSync(a).mtimeMs);
  for (const each of old.slice(KEPT_NATIVES)) if (each !== dir) fs.rmSync(each, { recursive: true, force: true });
  return dir;
}

/** `borrowed` : l'empreinte d'une app déjà construite, prise telle quelle (le JavaScript seul se mesure, sans attendre Gradle). */
export async function nativeApk(worktree, borrowed = null) {
  const hash = borrowed ?? nativeHash(worktree);
  const dir = path.join(NATIVES, hash);
  if (fs.existsSync(path.join(dir, "release.apk"))) {
    fs.utimesSync(dir, new Date(), new Date());
    return { hash, dir };
  }
  if (borrowed) throw new Error(`aucune app native gardée sous « ${borrowed} » (${fs.readdirSync(NATIVES).join(", ")})`);
  console.log(`▶ code natif nouveau (${hash}) : Gradle, une fois (file commune des compilations)`);
  const android = path.join(worktree, "apps/tv/android");
  await run("sh", [path.join(worktree, "core/tools/heavy.sh"), "./gradlew", "assembleRelease", "assembleDebug", "-x", "lint", "-x", "lintVitalAnalyzeRelease", "-x", "lintVitalReportRelease", "-x", "lintVitalRelease", "-PtentaclePerfApp=1", "-PreactNativeArchitectures=arm64-v8a", "--max-workers=4", "--no-daemon"], {
    cwd: android,
    env: { ...process.env, ANDROID_HOME: SDK, HEAVY_SLOTS: "2" },
  });
  const outputs = path.join(android, "app/build/outputs/apk");
  return { hash, dir: storeNative(hash, path.join(outputs, "release/app-release.apk"), path.join(outputs, "debug/app-debug.apk"), worktree) };
}

/** L'état du JavaScript : le commit, plus tout ce qui n'est pas commité. */
function jsState(worktree, entry) {
  const paths = ["apps/tv", "packages", "patches", "pnpm-lock.yaml"];
  const status = git(worktree, "status", "--porcelain", "-z", "-uall", "--", ...paths);
  const hash = crypto.createHash("sha256");
  hash.update(entry).update(git(worktree, "rev-parse", "HEAD")).update(git(worktree, "diff", "HEAD", "--", ...paths)).update(status);
  for (const line of status.split("\0")) if (line.startsWith("??")) {
    const full = path.join(worktree, line.slice(3));
    if (fs.existsSync(full) && fs.statSync(full).isFile()) hash.update(fs.readFileSync(full));
  }
  return hash.digest("hex").slice(0, 12);
}

/** L'APK du worktree : le natif de son empreinte, SON JavaScript (l'app, ou le banc UI). */
export async function worktreeApk(worktree, { bench = false, trace = false, borrowed = null } = {}) {
  const native = await nativeApk(worktree, borrowed);
  const entry = bench ? "harness/ui-bench/entry.js" : "index.js";
  const stamp = sha(`${native.hash} ${jsState(worktree, entry)}${trace ? " trace" : ""}`);
  const out = path.join(ROOT, "app", `${path.basename(worktree)}${bench ? "-banc" : trace ? "-modules" : ""}`);
  const apk = path.join(out, "app.apk");
  const stampFile = path.join(out, "empreinte");
  if (fs.existsSync(apk) && fs.existsSync(stampFile) && fs.readFileSync(stampFile, "utf8") === stamp) return { apk, stamp, debugApk: path.join(native.dir, "debug.apk") };

  const started = Date.now();
  const tv = path.join(worktree, "apps/tv");
  const work = `${out}.travail-${process.pid}`;
  fs.rmSync(work, { recursive: true, force: true });
  fs.mkdirSync(path.join(work, "assets"), { recursive: true });
  try {
    const js = path.join(work, "bundle.js");
    await run(process.execPath, [path.join(tv, "node_modules/react-native/cli.js"), "bundle", "--platform", "android", "--dev", "false", "--minify", "false", "--entry-file", entry, "--bundle-output", js, "--sourcemap-output", `${js}.map`, "--assets-dest", path.join(work, "res"), "--max-workers", "4"], {
      cwd: tv,
      env: { ...process.env, NODE_OPTIONS: "--max-old-space-size=3072", CI: "1" },
    });
    fs.mkdirSync(out, { recursive: true });
    if (trace) {
      const source = fs.readFileSync(js, "utf8");
      saveNames(path.join(out, "modules.json"), source, fs.readFileSync(`${js}.map`, "utf8"));
      fs.writeFileSync(js, instrument(source));
    }
    const hermesc = path.join(fs.realpathSync(path.join(tv, "node_modules/react-native")), "sdks/hermesc/osx-bin/hermesc");
    await run(hermesc, ["-w", "-emit-binary", "-max-diagnostic-width=80", "-O", "-output-source-map", "-out", path.join(work, "assets/index.android.bundle"), js]);
    const staged = path.join(work, "app.apk");
    fs.copyFileSync(path.join(native.dir, "release.apk"), staged, fs.constants.COPYFILE_FICLONE);
    warnMissingImages(path.join(work, "res"), staged);
    await run("zip", ["-q", "-0", staged, "assets/index.android.bundle"], { cwd: work });
    const aligned = path.join(work, "aligned.apk");
    await run(path.join(tools(), "zipalign"), ["-P", "16", "4", staged, aligned]);
    await run(path.join(tools(), "apksigner"), ["sign", "--ks", path.join(tv, "android/app/debug.keystore"), "--ks-pass", "pass:android", "--key-pass", "pass:android", "--ks-key-alias", "androiddebugkey", aligned]);
    fs.renameSync(aligned, apk);
    fs.writeFileSync(stampFile, stamp);
  } finally {
    fs.rmSync(work, { recursive: true, force: true });
  }
  console.log(`  JavaScript posé dans l'app en ${Math.round((Date.now() - started) / 1000)} s`);
  return { apk, stamp, debugApk: path.join(native.dir, "debug.apk") };
}

/** Une image importée par le JS (`require("x.png")`) vit dans les ressources, que l'échange ne refait pas : on le dit. */
function warnMissingImages(res, apk) {
  if (!fs.existsSync(res)) return;
  const wanted = fs.readdirSync(res, { recursive: true }).filter((f) => /\.\w+$/.test(f)).map((f) => path.basename(f).replace(/\.\w+$/, ""));
  const strings = execFileSync(path.join(tools(), "aapt2"), ["dump", "resources", apk], { encoding: "utf8", maxBuffer: 256 << 20 });
  const missing = wanted.filter((name) => !strings.includes(`/${name}`));
  if (missing.length) console.log(`⚠ image(s) neuve(s) du JavaScript absente(s) de l'app, donc invisible(s) ici : ${missing.join(", ")} — relancer avec --natif`);
}

export function forgetNative(worktree) {
  fs.rmSync(path.join(NATIVES, nativeHash(worktree)), { recursive: true, force: true });
}
