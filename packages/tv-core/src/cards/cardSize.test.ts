import { describe, expect, it } from "vitest";
import {
  CARD_SIZES,
  cardArtworkFor,
  cardMetricsOf,
  DEFAULT_CARD_SIZE,
  parseCardSize,
  type CardMetrics,
} from "./cardSize";

/** Les gabarits de la scène (`TV_STAGE.card`), recopiés : ce test ne dépend pas du thème. */
const BASE = {
  landscape: { width: 414, height: 233, radius: 16 },
  poster: { width: 186, height: 279, radius: 14 },
} as const;

/** La piste d'une rangée sur le canevas 1920 : après la navigation repliée, jusqu'à la marge de droite. */
const TRACK = 1920 - 168 - 96;
const GAP = 24;
/** Le canevas en hauteur, et ce qu'une rangée d'affiches prend autour de ses cartes (titre, légende, pied). */
const SCREEN_HEIGHT = 1080;
const ROW_CHROME = 72 + 88 + 58;
const FOCUS_SCALE = 1.07;
const SAFE_Y = 54;
/** La largeur d'une grille d'affiches, et son espacement (`PosterGrid`). */
const GRID_WIDTH = TRACK;

const cardsPerRow = (width: number) => (TRACK + GAP) / (width + GAP);
const gridPosterWidth = (columns: number) => Math.floor((GRID_WIDTH - GAP * (columns - 1)) / columns);

function expectFormatKept(metrics: CardMetrics) {
  expect(Math.abs(metrics.landscape.height - (metrics.landscape.width * 9) / 16)).toBeLessThanOrEqual(1);
  expect(Math.abs(metrics.poster.height - metrics.poster.width * 1.5)).toBeLessThanOrEqual(1);
}

describe("la taille lue du stockage", () => {
  it("rend une taille connue telle quelle", () => {
    for (const size of CARD_SIZES) expect(parseCardSize(size)).toBe(size);
  });

  it("rend la taille par défaut, Normale, pour rien, une valeur inconnue ou d'une autre casse", () => {
    expect(DEFAULT_CARD_SIZE).toBe("normal");
    expect(parseCardSize(null)).toBe("normal");
    expect(parseCardSize(undefined)).toBe("normal");
    expect(parseCardSize("")).toBe("normal");
    expect(parseCardSize("huge")).toBe("normal");
    expect(parseCardSize("Large")).toBe("normal");
  });

  it("une taille déjà choisie reste la sienne, Grande comprise", () => {
    expect(parseCardSize("large")).toBe("large");
    expect(parseCardSize("small")).toBe("small");
  });
});

describe("taille normale", () => {
  const metrics = cardMetricsOf("normal", BASE);

  it("rend les gabarits de la scène, à l'identique, et huit affiches de 186 par ligne", () => {
    expect(metrics.landscape).toBe(BASE.landscape);
    expect(metrics.poster).toBe(BASE.poster);
    expect(metrics.scale).toBe(1);
    expect(metrics.gridColumns).toBe(8);
    expect(gridPosterWidth(metrics.gridColumns)).toBe(BASE.poster.width);
  });

  it("garde les images d'avant (aucune requête de plus)", () => {
    const artwork = { landscapeWidth: 640, posterHeight: 480 };
    expect(cardArtworkFor(artwork, "normal")).toBe(artwork);
  });
});

describe("petite taille", () => {
  const metrics = cardMetricsOf("small", BASE);

  it("est plus petite que la normale, mais pas trop (au moins 80 %)", () => {
    expect(metrics.landscape.width).toBeLessThan(BASE.landscape.width);
    expect(metrics.landscape.width).toBeGreaterThanOrEqual(BASE.landscape.width * 0.8);
    expect(metrics.poster.width).toBeLessThan(BASE.poster.width);
    expect(metrics.poster.width).toBeGreaterThanOrEqual(BASE.poster.width * 0.8);
  });

  it("garde les formats 16:9 et 2:3", () => expectFormatKept(metrics));

  it("montre une vignette de plus par rangée, environ", () => {
    expect(cardsPerRow(metrics.landscape.width)).toBeGreaterThan(cardsPerRow(BASE.landscape.width) + 0.5);
    expect(cardsPerRow(metrics.landscape.width)).toBeLessThan(5.5);
  });

  it("ajoute une colonne aux grilles, dont l'affiche suit la petite affiche des rangées", () => {
    expect(metrics.gridColumns).toBe(9);
    expect(Math.abs(gridPosterWidth(metrics.gridColumns) - metrics.poster.width)).toBeLessThanOrEqual(12);
  });

  it("garde les images de la taille normale (déjà en cache)", () => {
    const artwork = { landscapeWidth: 412, posterHeight: 400 };
    expect(cardArtworkFor(artwork, "small")).toBe(artwork);
  });
});

describe("grande taille (Netflix)", () => {
  const metrics = cardMetricsOf("large", BASE);

  it("agrandit nettement les cartes : la vignette de toujours (493 points)", () => {
    expect(metrics.landscape.width).toBe(493);
    expect(metrics.poster.width).toBeGreaterThanOrEqual(BASE.poster.width * 1.18);
  });

  it("garde les formats 16:9 et 2:3", () => expectFormatKept(metrics));

  it("montre un peu plus de trois vignettes par rangée, comme Netflix", () => {
    const shown = cardsPerRow(metrics.landscape.width);
    expect(shown).toBeGreaterThanOrEqual(3);
    expect(shown).toBeLessThan(3.8);
  });

  it("tient une rangée d'affiches focalisée entière dans l'écran, marges de sécurité comprises", () => {
    expect(metrics.poster.height * FOCUS_SCALE + ROW_CHROME).toBeLessThan(SCREEN_HEIGHT - 2 * SAFE_Y);
  });

  it("retire deux colonnes aux grilles", () => {
    expect(metrics.gridColumns).toBe(6);
    expect(gridPosterWidth(metrics.gridColumns)).toBeGreaterThan(gridPosterWidth(8));
  });

  it("demande des images agrandies d'autant : la grande carte reste nette", () => {
    const tvos = cardArtworkFor({ landscapeWidth: 640, posterHeight: 480 }, "large");
    expect(tvos).toEqual({ landscapeWidth: 762, posterHeight: 572 });
    // Android TV (un pixel par point, rien n'y grossit) : la grande vignette, à deux points près.
    const android = cardArtworkFor({ landscapeWidth: 412, posterHeight: 400 }, "large");
    expect(android.landscapeWidth).toBeGreaterThanOrEqual(metrics.landscape.width - 3);
    expect(android.posterHeight).toBeGreaterThanOrEqual(Math.floor(metrics.poster.height * FOCUS_SCALE) - 8);
  });
});

describe("les trois tailles ensemble", () => {
  it("vont du plus petit au plus grand, dans l'ordre du réglage", () => {
    const widths = CARD_SIZES.map((size) => cardMetricsOf(size, BASE).landscape.width);
    expect([...widths].sort((a, b) => a - b)).toEqual(widths);
    const columns = CARD_SIZES.map((size) => cardMetricsOf(size, BASE).gridColumns);
    expect([...columns].sort((a, b) => b - a)).toEqual(columns);
  });
});
