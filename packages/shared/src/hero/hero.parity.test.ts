/**
 * Parité de la bannière de l'accueil avec le cœur Rust
 * (`core/crates/tentacle-core/src/library/home/hero.rs`) : intentions
 * `library.heroPick`, `heroImages`, `heroModes`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { ServerCapability } from "../serverCapabilities/serverCapabilities";
import type { MediaItem } from "../types/media";
import { heroImageCandidates, heroImageFor } from "./heroImage";
import { heroModeHintKey, heroModeLabelKey, heroModesOffered, isHeroMode, recoHeroKindOf } from "./heroModes";
import { pickHeroMedia, type HeroMediaMode } from "./heroPick";

const it = (id: string, type: MediaItem["Type"], extra: Partial<MediaItem> = {}): MediaItem => ({ Id: id, Name: id, Type: type, ...extra }) as MediaItem;
const wide = (id: string) => it(id, "Movie", { BackdropImageTags: [`b-${id}`] });
const bare = (id: string) => it(id, "Movie", { ImageTags: {} });

const IMAGED: MediaItem[] = [
  bare("m0"), it("m1", "Movie"), wide("m2"), it("m3", "Movie", { BackdropImageTags: [""], ImageTags: { Thumb: "t", Primary: "p" } }),
  it("m4", "Movie", { BackdropImageTags: ["b"], ParentBackdropImageTags: ["pb"], ParentBackdropItemId: "parent", ImageTags: { Primary: "p" } }),
  it("m5", "Movie", { BackdropImageTags: ["b"], ParentBackdropImageTags: ["pb"], ParentBackdropItemId: "m5" }),
  it("m6", "Movie", { ParentBackdropImageTags: ["pb"] }), it("m7", "Movie", { ParentBackdropImageTags: ["pb"], ParentBackdropItemId: "" }),
  it("e1", "Episode", { BackdropImageTags: ["eb"], ParentBackdropImageTags: ["pb"], SeriesId: "s1", SeriesPrimaryImageTag: "sp", ImageTags: { Primary: "ep" } }),
  it("e2", "Episode", { ParentBackdropImageTags: ["pb"], ParentBackdropItemId: "season", SeriesId: "s1" }),
  it("e3", "Episode", { ParentBackdropImageTags: ["pb"] }), it("e4", "Episode", { SeriesId: "s1", SeriesPrimaryImageTag: "sp" }),
  it("e5", "Episode", { SeriesId: "", SeriesPrimaryImageTag: "sp" }), it("e6", "Episode", { SeriesId: "s1" }),
];

interface Inputs { resume?: MediaItem[]; featured?: MediaItem[]; fixed?: MediaItem | null; fixedLoaded?: boolean }
const RESUME = [bare("r0"), wide("r1"), wide("r2")];
const FEATURED = [wide("f1"), bare("f0"), wide("f2"), wide("f3"), wide("f4"), wide("f5"), wide("f6")];
const PICKS: Array<{ name: string; mode: string; inputs?: Inputs; max?: number }> = [
  { name: "reprise : rien n'a répondu", mode: "resume" },
  { name: "reprise : ses titres avec image", mode: "resume", inputs: { resume: RESUME, featured: FEATURED } },
  { name: "reprise vide, mis en avant pas encore là", mode: "resume", inputs: { resume: [] } },
  { name: "reprise sans image : les titres mis en avant, cinq au plus", mode: "resume", inputs: { resume: [bare("r0")], featured: FEATURED } },
  { name: "reprise et mis en avant vides", mode: "resume", inputs: { resume: [], featured: [] } },
  { name: "hasard : pas encore là", mode: "random", inputs: { resume: RESUME } },
  { name: "hasard : les titres mis en avant", mode: "random", inputs: { resume: RESUME, featured: FEATURED }, max: 3 },
  { name: "hasard sans image : le repli", mode: "random", inputs: { resume: RESUME, featured: [bare("f0")] } },
  { name: "hasard vide, reprise pas encore là", mode: "random", inputs: { featured: [] } },
  { name: "épinglé : pas encore lu", mode: "fixed", inputs: { resume: RESUME, featured: FEATURED } },
  { name: "épinglé : le titre, avec image", mode: "fixed", inputs: { fixed: wide("x"), fixedLoaded: true, resume: RESUME } },
  { name: "épinglé avec image, zéro titre demandé : il reste", mode: "fixed", inputs: { fixed: wide("x"), fixedLoaded: true }, max: 0 },
  { name: "épinglé sans image : le repli", mode: "fixed", inputs: { fixed: bare("x"), fixedLoaded: true, resume: RESUME } },
  { name: "épinglé disparu : le repli", mode: "fixed", inputs: { fixed: null, fixedLoaded: true, resume: [], featured: FEATURED } },
  { name: "recommandations : le repli de la bibliothèque", mode: "reco", inputs: { resume: RESUME, featured: FEATURED } },
  { name: "mode inconnu : le repli", mode: "autre", inputs: { resume: [], featured: FEATURED }, max: 2 },
];

const CAPS: ServerCapability[][] = [[], ["home.heroRecoKinds"], ["jellyfin.health"]];
const CURRENTS = [undefined, null, "resume", "recoMovies", "recoSeries", "reco", "fixed", "autre"];

describe("bannière de l'accueil — parité", () => {
  parityCases(
    "library/hero-pick.cases.json",
    PICKS.map(({ name, mode, inputs, max }): ParityInput<{ mode: string; inputs?: Inputs; max?: number }> => ({ name, input: { mode, inputs, max } })),
    ({ mode, inputs = {}, max }) =>
      pickHeroMedia(mode as HeroMediaMode, { resume: inputs.resume, featured: inputs.featured, fixed: inputs.fixedLoaded ? inputs.fixed ?? null : undefined }, max),
  );
  parityCases(
    "library/hero-images.cases.json",
    [[], ["m4/Backdrop", "e1/Backdrop", "s1/Backdrop", "m3/Thumb", "m2/Backdrop"]].map((failed) => ({ name: `${failed.length} image(s) en échec`, input: { items: IMAGED, failed } })),
    ({ items, failed }) => items.map((item) => ({ candidates: heroImageCandidates(item), image: heroImageFor(item, new Set(failed)) })),
  );
  parityCases(
    "library/hero-modes.cases.json",
    CAPS.flatMap((capabilities) => CURRENTS.map((current) => ({ name: `capacités ${capabilities.join(",") || "aucune"}, mode ${String(current)}`, input: { capabilities, current } }))),
    ({ capabilities, current }) => {
      const mode = current ?? "";
      return {
        offered: heroModesOffered(new Set(capabilities), current), known: isHeroMode(mode), recoKind: recoHeroKindOf(current),
        labelKey: heroModeLabelKey(mode), hintKey: heroModeHintKey(mode),
      };
    },
  );
});
