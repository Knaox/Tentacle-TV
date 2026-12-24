/**
 * Parité du CATALOGUE DES RÉGLAGES (mobile et web étroit, web large et bureau)
 * avec le cœur Rust (`accounts/settings_catalog/`) — cas communs
 * `core/parity/accounts/settingsCatalog.cases.json`. Les tables y sont
 * comparées EN ENTIER ; chaque contexte dit ce qu'il laisse paraître.
 *
 * La recherche reçoit un traducteur d'ESSAI, le même des deux côtés : le texte
 * d'une clé est la suite de ses segments (« entries.theme.label » → « entries theme label »).
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { ServerCapability } from "../serverCapabilities/serverCapabilities";
import {
  DESKTOP_ONLY_SETTINGS, LEGACY_SETTINGS_SECTION_ALIASES, SETTINGS_CONTROLS, SETTINGS_PANE_SCOPES, SETTINGS_SECTIONS,
  WIDE_EQUIVALENTS, WIDE_LEGACY_PATHS, WIDE_SETTINGS_BY_ID, WIDE_SETTINGS_SECTIONS,
  findSettingsSection, firstWideSection, normalizeSettingsQuery, resolveSettingsSection, searchWideSettings, settingScopeOf,
  settingsSectionSummary, settingsSectionTarget, visibleSettingsGroups, visibleSettingsSections, visibleWideGroups,
  visibleWideSections, wideSettingPath,
  type SettingsAbility, type SettingsControlId, type SettingsI18nRef, type SettingsSectionId, type WideSettingId,
  type WideSettingsContext,
} from "./index";

/** Le contexte tel qu'il traverse : les ensembles en listes. */
type Ctx = Omit<Partial<WideSettingsContext>, "capabilities" | "abilities"> & { capabilities?: string[]; abilities?: string[] };

type Op =
  | { op: "catalog" } | { op: "wideCatalog" } | { op: "scopes" } | { op: "widePaths" }
  | { op: "view"; ctx: Ctx; selected: string | null }
  | { op: "find"; id: string }
  | { op: "wideView"; ctx: Ctx }
  | { op: "normalize"; text: string }
  | { op: "search"; query: string; ctx: Ctx };

const ALL_ABILITIES = ["tickets", "manageAccount", "pairDevices", "push", "invites"];
const CAPABILITIES = ["playback.stillWatching", "trailers.preview", "reco.trending", "family.launchPlatforms"];
const FULL: Ctx = {
  platform: "mobile", capabilities: CAPABILITIES, offline: false, isAdmin: true, offlineVisible: true, canGoOffline: true,
  family: true, canSwitchProfile: true, liquidGlass: true, advancedEngine: true, engineOptions: true, abilities: ALL_ABILITIES,
  bootIntro: true, liveTransfers: true, profileSession: false,
  desktopApp: true, glassToggle: true, octave: true, downloads: true, backgroundTransfers: true, hardwareDecoding: true,
  hdrAuto: true, linuxSession: true, vigieReco: true,
};
const BARE: Ctx = { platform: "web", capabilities: [], abilities: [] };
const CONTEXTS: [string, Ctx][] = [
  ["tout permis, mobile", FULL],
  ["tout permis, web", { ...FULL, platform: "web" }],
  ["rien, web", BARE],
  ["rien, mobile", { ...BARE, platform: "mobile" }],
  ["hors ligne", { ...FULL, offline: true }],
  ["hors ligne, sans titres gardés", { ...FULL, offline: true, offlineVisible: false }],
  ["session de profil", { ...FULL, profileSession: true }],
  ["pas administrateur, aucun droit", { ...FULL, isAdmin: false, abilities: [] }],
  ["droits : push seul", { ...FULL, abilities: ["push"] }],
  ["droits : jumeler seul", { ...FULL, abilities: ["pairDevices"], offlineVisible: false }],
  ["sans Famille", { ...FULL, family: false, canSwitchProfile: false }],
  ["Famille sans rien à montrer", { ...FULL, familyEntry: false }],
  ["« Qui regarde ? » pas proposé", { ...FULL, launchAsked: false }],
  ["serveur d'avant : aucune capacité", { ...FULL, capabilities: [] }],
  ["navigateur large", { ...FULL, platform: "web", desktopApp: false, glassToggle: false, downloads: false, backgroundTransfers: undefined, hardwareDecoding: false, hdrAuto: false, linuxSession: false }],
  ["bureau sans Octave ni Vigie", { ...FULL, platform: "web", octave: false, vigieReco: false }],
  ["bureau, Vigie pas encore su", { ...FULL, platform: "web", vigieReco: undefined, backgroundTransfers: false }],
  ["téléphone sans verre ni lecteur avancé", { ...FULL, liquidGlass: false, advancedEngine: false, engineOptions: false, bootIntro: false, liveTransfers: false }],
];

const toContext = (ctx: Ctx): WideSettingsContext => ({
  ...(ctx as unknown as WideSettingsContext),
  capabilities: new Set((ctx.capabilities ?? []) as ServerCapability[]),
  abilities: new Set((ctx.abilities ?? []) as SettingsAbility[]),
  // Les faits absents valent « faux » dans le cœur : les poser ici aussi.
  offline: ctx.offline ?? false, isAdmin: ctx.isAdmin ?? false, offlineVisible: ctx.offlineVisible ?? false,
  canGoOffline: ctx.canGoOffline ?? false, family: ctx.family ?? false, canSwitchProfile: ctx.canSwitchProfile ?? false,
  liquidGlass: ctx.liquidGlass ?? false, advancedEngine: ctx.advancedEngine ?? false, engineOptions: ctx.engineOptions ?? false,
  bootIntro: ctx.bootIntro ?? false, liveTransfers: ctx.liveTransfers ?? false, profileSession: ctx.profileSession ?? false,
  desktopApp: ctx.desktopApp ?? false, glassToggle: ctx.glassToggle ?? false, octave: ctx.octave ?? false,
  downloads: ctx.downloads ?? false, hardwareDecoding: ctx.hardwareDecoding ?? false, hdrAuto: ctx.hdrAuto ?? false,
  linuxSession: ctx.linuxSession ?? false,
});

const INPUTS: ParityInput<Op>[] = [];
const add = (name: string, input: Op) => INPUTS.push({ name, input });

add("les tables du mobile et du web étroit", { op: "catalog" });
add("les tables du web large", { op: "wideCatalog" });
add("la portée de chaque réglage sur place", { op: "scopes" });
add("le lien de chaque réglage du web large", { op: "widePaths" });
for (const id of ["account", "playback", "devices", "offline", "notifications", "help", "appearance", "server", "inconnue", ""]) {
  add(`rubrique « ${id} »`, { op: "find", id });
}
for (const [name, ctx] of CONTEXTS) {
  add(`mobile et étroit — ${name}`, { op: "view", ctx, selected: null });
  add(`web large — ${name}`, { op: "wideView", ctx });
}
add("rubrique choisie gardée", { op: "view", ctx: FULL, selected: "offline" });
add("rubrique choisie disparue hors ligne", { op: "view", ctx: { ...FULL, offline: true }, selected: "account" });
add("rubrique choisie inconnue", { op: "view", ctx: FULL, selected: "appearance" });
for (const text of ["Sous-titres", "  ÉCRAN   d'accueil ", "Qui regarde ?", "4K · HDR10+", "", "---", "Œuvre ß İstanbul", "a b\tc"]) {
  add(`saisie « ${text} »`, { op: "normalize", text });
}
const WEB: Ctx = { ...FULL, platform: "web" };
for (const query of ["theme", "THÈ", "playback", "family pin", "familypin", "reco", "label", "entries reco", "groups security", "sections", "x", "", "   ", "trailer delay", "skip", "description", "pass"]) {
  add(`recherche « ${query} »`, { op: "search", query, ctx: WEB });
}
add("recherche hors ligne « reco »", { op: "search", query: "reco", ctx: { ...WEB, offline: true } });
add("recherche sans droits « password »", { op: "search", query: "password", ctx: { ...WEB, abilities: [] } });

const fakeText = (ref: SettingsI18nRef) => ref.key.replace(/\./g, " ");

function run(input: Op): unknown {
  switch (input.op) {
    case "catalog":
      return {
        sections: SETTINGS_SECTIONS, controls: SETTINGS_CONTROLS, paneScopes: SETTINGS_PANE_SCOPES,
        desktopOnly: DESKTOP_ONLY_SETTINGS, legacyAliases: LEGACY_SETTINGS_SECTION_ALIASES,
      };
    case "wideCatalog":
      return { sections: WIDE_SETTINGS_SECTIONS, legacyPaths: WIDE_LEGACY_PATHS, equivalents: WIDE_EQUIVALENTS };
    case "scopes":
      return Object.fromEntries((Object.keys(SETTINGS_CONTROLS) as SettingsControlId[]).map((id) => [id, settingScopeOf(id)]));
    case "widePaths":
      return Object.fromEntries((Object.keys(WIDE_SETTINGS_BY_ID) as WideSettingId[]).map((id) => [id, wideSettingPath(id)]));
    case "find":
      return findSettingsSection(input.id)?.id ?? null;
    case "view": {
      const ctx = toContext(input.ctx);
      return {
        sections: visibleSettingsSections(ctx).map((section) => ({
          id: section.id,
          target: settingsSectionTarget(section, ctx),
          summary: settingsSectionSummary(section, ctx)?.key ?? null,
          // Les tables entières sont comparées une fois (« catalog ») : ici, les identifiants suffisent.
          groups: visibleSettingsGroups(section, ctx).map((group) => ({
            title: group.title?.key ?? null,
            scope: group.scope ?? null,
            entries: group.entries.map((entry) => `${entry.kind}:${entry.id}`),
          })),
        })),
        selected: resolveSettingsSection(input.selected as SettingsSectionId | null, ctx),
      };
    }
    case "wideView": {
      const ctx = toContext(input.ctx);
      return {
        sections: visibleWideSections(ctx).map((section) => ({
          id: section.id,
          groups: visibleWideGroups(section, ctx).map((group) => ({ id: group.id, entries: group.entries.map((entry) => entry.id) })),
        })),
        first: firstWideSection(ctx),
      };
    }
    case "normalize":
      return normalizeSettingsQuery(input.text);
    case "search":
      return searchWideSettings(input.query, toContext(input.ctx), fakeText).map((hit) => ({
        entryId: hit.entry.id, sectionId: hit.section.id, groupId: hit.group.id, score: hit.score,
      }));
  }
}

describe("accounts/settingsCatalog", () => {
  parityCases<Op, unknown>("accounts/settingsCatalog.cases.json", INPUTS, run);
});
