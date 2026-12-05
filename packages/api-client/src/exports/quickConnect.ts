// La connexion rapide : valider un appareil depuis celui-ci (S1205).
export {
  decideStep,
  lookupStep,
  quickConnectApproveApi,
  quickConnectEntryShown,
  quickConnectRefusalOf,
  type QuickConnectApprovalRefusal,
  type QuickConnectApprovalStep,
  type QuickConnectApproveApi,
} from "../quickConnect/quickConnectApprove";
export { useQuickConnectEntry } from "../quickConnect/useQuickConnectEntry";
