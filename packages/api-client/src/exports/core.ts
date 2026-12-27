// Le cœur Rust : la porte de l'application (remise une fois au démarrage) et
// ce que les crochets lisent déjà par elle.
export {
  provideCoreDoor, getCoreDoorState, readyCoreDoor, whenCoreDoorSettled, subscribeCoreDoor, onCoreDoorReady, useCoreDoorState,
  type CoreDoorState, type CoreDoorStatus,
} from "../core/coreDoorStore";
export { askCore, CORE_ASK_TIMEOUT_MS } from "../core/askCore";
export { coreRule } from "../core/coreRule";
export {
  readServerCapabilities, settledServerCapabilities, serverCapabilitiesOrigin, type CapabilitiesOrigin,
} from "../core/coreCapabilities";
export {
  startCoreSession, restoreCoreSession, configureCoreSession, setCoreLanguage, sessionKeyWritten, coreHostStorage,
  getCoreSession, subscribeCoreSession, useCoreSession, CORE_SESSION_KEYS, type CoreSessionSettings,
} from "../core/coreSession";
export { getCoreFeatures, useCoreFeatures, useCoreFeature, CoreFeature, type CoreFeatures } from "../core/coreFeatures";
// La route vers Jellyfin, décidée par le cœur : l'app dit quand son réseau change.
export {
  getJellyfinRoute, subscribeJellyfinRoute, reportNetworkChanged, jellyfinRouteFor, type AppliedJellyfinRoute,
} from "../core/jellyfinRoute";
export {
  findJellyfinServer, loginDirect, logoutCore, startQuickConnect, validateCoreSession,
  type JellyfinServerFound, type QuickConnectAttempt,
} from "../core/directConnection";
// TRANSITION — ce que le mode en cours sait rendre : une garde par fonction, lue dans l'état du cœur.
export { provideDirectMark, directMarkWritten, inDirectSession, subscribeDirectSession } from "../core/directSession";
export {
  functionHere, useFunctionHere, SERVER_ONLY_FUNCTIONS,
  type FunctionKey, type ServerOnlyFunction, type CoreFunction,
} from "../core/functionHere";
