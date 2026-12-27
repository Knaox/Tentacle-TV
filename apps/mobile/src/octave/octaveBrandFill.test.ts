import { readdirSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";

/**
 * Lot « Octave mobile, deuxième passe » (o1) : l'action principale d'Octave —
 * « Lecture », l'appel d'une feuille — prend le dégradé ROSE de marque par un
 * seul chemin (`OctaveBrandFill` / `OctavePlayButton`), jamais le violet seul
 * de Tentacle (`cta.brandBg`) ; et la barre, devenue celle de l'app, montre les
 * onglets que CE compte a, le retour aux films étant le commutateur de l'en-tête.
 */
const ROOT = __dirname;

function sources(dir: string): string[] {
  return readdirSync(dir).flatMap((name) => {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) return sources(path);
    return /\.tsx?$/.test(name) && !/\.test\.ts$/.test(name) ? [path] : [];
  });
}

describe("Octave mobile : le dégradé de marque, un seul chemin", () => {
  it("aucun écran d'Octave ne remplit un bouton du violet seul (`cta.brandBg`)", () => {
    const offenders = sources(ROOT).filter((path) => /colors\.cta\.brandBg\b/.test(readFileSync(path, "utf8")));
    expect(offenders).toEqual([]);
  });

  it("le remplissage de marque va du violet au rose", () => {
    const colors = readFileSync(join(ROOT, "theme/octaveColors.ts"), "utf8");
    expect(colors).toMatch(/brandFill: \[colors\.brand\.violet, colors\.brand\.accent\]/);
  });

  it("« À l'écoute » n'a qu'un geste en dégradé : la lecture", () => {
    const actions = sources(join(ROOT, "player")).filter((path) => /kind="action"/.test(readFileSync(path, "utf8")));
    expect(actions.map((path) => path.slice(ROOT.length + 1))).toEqual(["player/screen/Transport.tsx"]);
  });
});

describe("Octave mobile : ses onglets dans la barre de l'app", () => {
  const binding = readFileSync(join(ROOT, "shell/MusicShellBinding.tsx"), "utf8");
  const items = readFileSync(join(ROOT, "shell/octaveNavItems.ts"), "utf8");

  it("la pilule garde les destinations, la recherche est à part, dans la loupe", () => {
    expect(items).toMatch(/OCTAVE_PILL_ITEMS[^=]*= OCTAVE_NAV_ITEMS\.filter\(\(item\) => item\.tab !== "search"\)/);
    // « Hors ligne » passe par la porte du hors ligne (lot fl) : la coquille reçoit les entrées que CE compte voit.
    expect(binding).toContain("visibleNavItems(OCTAVE_PILL_ITEMS, offlineTab.shown)");
    expect(binding).toContain('openSearch: press("search")');
  });
});

describe("Octave mobile : le commutateur films / musique, à gauche de l'avatar", () => {
  const topBar = readFileSync(join(ROOT, "layout/OctaveTopBar.tsx"), "utf8");
  const account = readFileSync(join(ROOT, "account/OctaveAccountScreen.tsx"), "utf8");

  it("en tête des pages racines, avant l'avatar", () => {
    const leave = topBar.indexOf('<ModeSwitch mode="music" />');
    expect(leave).toBeGreaterThan(0);
    expect(topBar.indexOf("<OctaveAccountButton />")).toBeGreaterThan(leave);
  });

  it("pas dans le hub « Compte »", () => {
    expect(account).not.toMatch(/useLeaveOctave\(|<LeaveOctavePill|import .*Leave/);
  });
});
