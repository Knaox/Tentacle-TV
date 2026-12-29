// Demander, suivre, écrire par le moteur Rust : ce que les écrans du mobile emploient. Ni durée, ni clé, ni liste
// à relire dans un écran : le moteur les décide (`core/…/freshness`).
export { attachCoreData, type CoreData } from "../core/data/coreData";
export { CoreScreenActive, useCoreScreenActive } from "../core/data/coreScreenActive";
export {
  useCoreQuery, useCorePrefetch, prefetchCore,
  type CoreQuery, type CoreQueryOptions, type CoreQueryStatus,
} from "../core/data/useCoreQuery";
export { useCorePages, type CorePages } from "../core/data/useCorePages";
export { useCoreGesture, runCoreGesture, type CoreGesture, type CoreGestureOptions } from "../core/data/useCoreGesture";
export { coreKey, corePagesKey } from "../core/data/coreKey";
export type { CoreCache } from "../core/data/coreCache";
export { useCoreEvent, type CoreEventOf } from "../core/data/useCoreEvent";
export { useWhenTexts, useDayTexts, useClockTexts, useDurationTexts, useSizeTexts } from "../core/data/useCoreTexts";
export { askOrRefuse, CoreRefusal, NO_CORE, RATE_LIMITED } from "../core/data/askOrRefuse";
export { CORE_FEATURE_KEYS, type CoreFeatureKey } from "../core/coreFeatureKeys";
