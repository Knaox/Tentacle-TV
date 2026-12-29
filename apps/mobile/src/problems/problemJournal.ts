/**
 * Un échec montré entre au journal de l'appareil. Le moteur le tient (`core/…/playback/problems/journal.rs`) : il y joint la
 * lecture en cours et la version du serveur, et n'y garde ni jeton ni adresse. L'app dit ce qu'elle seule sait.
 */
import { Platform } from "react-native";
import * as Application from "expo-application";
import Constants from "expo-constants";
import * as Device from "expo-device";
import type { ProblemAppliance } from "@tentacle-tv/core/generated/ProblemAppliance";
import type { ProblemModel } from "@tentacle-tv/core/generated/ProblemModel";
import { askCore, whenCoreDoorSettled } from "@tentacle-tv/api-client";

let currentScreen: string | undefined;

/** L'écran courant, suivi par la racine (`ProblemJournalBinding`). */
export function setProblemScreen(pathname: string): void {
  currentScreen = pathname;
}

function formFactor(): string {
  if (Device.deviceType === Device.DeviceType.TABLET) return "tablet";
  if (Device.deviceType === Device.DeviceType.PHONE) return "phone";
  return Platform.OS === "ios" && Platform.isPad ? "tablet" : "phone";
}

const appliance = (): ProblemAppliance => ({
  platform: Platform.OS,
  osVersion: String(Platform.Version),
  formFactor: formFactor(),
  appVersion: Application.nativeApplicationVersion ?? Constants.expoConfig?.version ?? undefined,
  appBuild: Application.nativeBuildVersion ?? undefined,
});

interface NoteOptions {
  /** Les lignes des détails, déjà traduites. */
  lines?: string[];
  /** L'écran où le message s'est montré, si ce n'est pas l'écran courant. */
  screen?: string;
}

/** Noter un message montré. Jamais d'exception : le journal n'est qu'une aide. */
export function noteProblem(model: Pick<ProblemModel, "code" | "severity" | "details">, options: NoteOptions = {}): void {
  const { code, severity, details } = model;
  const note = { code, severity, details, lines: options.lines, screen: options.screen ?? currentScreen, appliance: appliance() };
  void whenCoreDoorSettled()
    .then((door) => door && askCore(door, { domain: "playback", type: "problemNoted", note }))
    .catch(() => undefined);
}
