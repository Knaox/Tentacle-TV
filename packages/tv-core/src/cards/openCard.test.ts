import { describe, expect, it } from "vitest";
import { OPEN_CARD_HEIGHT, OPEN_PAGE, OPEN_ROW, openCardIsPast, openCardLeft, openCardMetricsOf, openFirstRowReveal, openPageBottomRoom, openRowEntry, openRowHead, openRowMounted, openRowShift, openRowReveal, openStageRect, OPEN_CARD_LIFT, OPEN_CARD_MOTION, OPEN_PASSED } from "./openCard";
import { CARD_SIZES, DEFAULT_CARD_SIZE } from "./cardSize";

describe("la carte qui s'ouvre", () => {
  it("une seule hauteur par préréglage ; Normale (le défaut) porte les cotes de l'artefact", () => {
    expect(DEFAULT_CARD_SIZE).toBe("normal");
    expect(openCardMetricsOf("normal")).toMatchObject({ height: 420, posterWidth: 280, openWidth: 747, posterRadius: 20, openRadius: 20, gap: 24 });
    expect(openCardMetricsOf("large")).toMatchObject({ height: 500, posterWidth: 333, openWidth: 889 });
    expect(openCardMetricsOf("small")).toMatchObject({ height: 360, posterWidth: 240, openWidth: 640 });
    // Les trois préréglages vont du plus petit au plus grand.
    const heights = CARD_SIZES.map((s) => OPEN_CARD_HEIGHT[s]);
    expect([...heights].sort((a, b) => a - b)).toEqual(heights);
  });

  it("la carte ouverte garde la hauteur de l'affiche, en 16:9", () => {
    for (const size of CARD_SIZES) {
      const m = openCardMetricsOf(size);
      expect(Math.abs(m.openWidth / m.height - 16 / 9)).toBeLessThan(0.01);
      expect(Math.abs(m.posterWidth / m.height - 2 / 3)).toBeLessThan(0.01);
    }
  });

  it("la rangée a une hauteur FIXE, et la suivante se montre dessous", () => {
    expect(openCardMetricsOf("normal").rowHeight).toBe(72 + 420 + 58);
    for (const size of CARD_SIZES) {
      const m = openCardMetricsOf(size);
      // Sous la rangée focalisée, posée à l'ancrage : le titre de la suivante et un bon tiers de ses affiches.
      expect(OPEN_PAGE.anchorTop + m.rowHeight + OPEN_ROW.titleHeight + m.height / 3).toBeLessThan(1080);
    }
  });

  it("la bande-annonce se joue au rectangle de la carte ouverte, toujours le même", () => {
    const m = openCardMetricsOf("normal");
    expect(openStageRect(m, 168, OPEN_PAGE.anchorTop)).toEqual({ x: 168, y: 92 + 72, width: 747, height: 420, radius: 20 });
    // La carte grossit depuis son centre : le rectangle la suit, au même centre.
    const lifted = openStageRect(m, 168, OPEN_PAGE.anchorTop, OPEN_CARD_LIFT);
    expect(lifted.x + lifted.width / 2).toBeCloseTo(168 + 747 / 2, 6);
    expect(lifted.y + lifted.height / 2).toBeCloseTo(164 + 210, 6);
    expect(lifted.width / lifted.height).toBeCloseTo(747 / 420, 6);
  });

  it("chaque page a son ancrage ; la dernière rangée s'y pose comme les autres", () => {
    const m = openCardMetricsOf("normal");
    expect(openRowReveal(OPEN_PAGE.anchorTop)).toEqual({ mode: "anchor", top: 92 });
    expect(openRowReveal(OPEN_PAGE.listAnchorTop)).toEqual({ mode: "anchor", top: 84 });
    // Le même objet à chaque appel : une rangée mémoïsée ne se redessine pas.
    expect(openRowReveal(92)).toBe(openRowReveal(92));
    for (const top of [OPEN_PAGE.anchorTop, OPEN_PAGE.listAnchorTop]) expect(openPageBottomRoom(m, top) + top + m.rowHeight).toBe(1080);
  });

  it("une section passée sort entière de l'écran", () => {
    for (const top of [OPEN_PAGE.anchorTop, OPEN_PAGE.listAnchorTop]) expect(OPEN_PASSED.shift).toBeGreaterThan(top - OPEN_ROW.rowGap);
  });

  it("une flèche tenue n'ouvre aucune carte : la répétition va plus vite que l'attente", () => {
    expect(OPEN_CARD_MOTION.delayMs).toBeGreaterThan(200);
  });

  it("sous la scène, le titre de la première rangée se lit, et ses affiches affleurent", () => {
    const cards = OPEN_PAGE.heroTop + OPEN_PAGE.heroHeight + OPEN_PAGE.heroGap + OPEN_ROW.titleHeight;
    expect(cards).toBeLessThan(OPEN_PAGE.height);
  });

  it("la carte focalisée se pose au bord gauche ; celles d'avant sont passées", () => {
    const m = openCardMetricsOf("normal");
    expect(openRowShift(0, m)).toBe(0);
    expect(openRowShift(3, m)).toBe(3 * (280 + 24));
    expect(openCardLeft(3, m) - openRowShift(3, m)).toBe(0);
    expect(openCardIsPast(1, 3)).toBe(true);
    expect(openCardIsPast(3, 3)).toBe(false);
    expect(openCardIsPast(4, 3)).toBe(false);
  });

  it("on entre dans une rangée par la carte posée à son retrait, jamais par celle d'en face", () => {
    // Retrait 176 ; deux cartes passées à gauche, l'ouverte au retrait, les suivantes poussées.
    expect(openRowEntry([-562, -193, 176, 1101, 1470], 176)).toBe(2);
    // En plein mouvement de la rangée : la plus proche du retrait.
    expect(openRowEntry([150, 519, 888], 176)).toBe(0);
    expect(openRowEntry([], 176)).toBe(-1);
  });

  it("une rangée ne monte que sa tête, puis quelques cartes d'avance, par paquets", () => {
    // Au repos : la tête seule (6), jamais plus que la rangée.
    expect(openRowMounted(0, 6, -1, 24)).toBe(6);
    expect(openRowMounted(0, 6, -1, 3)).toBe(3);
    // Le focus avance : rien tant qu'il reste quatre cartes d'avance.
    expect(openRowMounted(6, 6, 1, 24)).toBe(6);
    // Il s'en approche : un paquet de huit d'un coup.
    expect(openRowMounted(6, 6, 2, 24)).toBe(14);
    // Une rafale qui saute loin : jusqu'à elle, et quatre au-delà.
    expect(openRowMounted(14, 6, 20, 24)).toBe(24);
    // Ce qui est monté le reste.
    expect(openRowMounted(14, 6, 0, 24)).toBe(14);
    // La tête : ce qui tient à l'écran depuis le retrait (Normale : 280 + 24), et la suivante.
    expect(openRowHead(openCardMetricsOf("normal"), 168)).toBe(7);
  });
});

describe("la première rangée d'une page", () => {
  it("laisse la page en haut quand elle commence sous son nom, sinon se pose comme les autres", () => {
    // « Films » (366) et « Mes favoris » (342) ; sous les boutons de Ma liste (448), elle défile.
    for (const top of [366, 342]) expect(openFirstRowReveal(top, OPEN_PAGE.listAnchorTop)).toEqual({ mode: "start" });
    expect(openFirstRowReveal(448, OPEN_PAGE.listAnchorTop)).toEqual({ mode: "anchor", top: 84 });
    // Pas encore posée : l'ancrage de la page.
    expect(openFirstRowReveal(null, OPEN_PAGE.listAnchorTop)).toEqual({ mode: "anchor", top: 84 });
  });
});
