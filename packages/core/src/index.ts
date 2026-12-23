/**
 * `@tentacle-tv/core` — la face JavaScript du cœur Rust de Tentacle TV.
 *
 * - la porte (`createCoreDoor`), le contrat d'un habit (`CoreHabit`) et la
 *   question typée (`ask`) ;
 * - les services de la plateforme (`HostServices`) : le stockage de l'app, le
 *   coffre et l'identité de l'appareil, que le cœur demande par la porte ;
 * - les types des messages, GÉNÉRÉS depuis le Rust (`cargo test`, ts-rs, dans
 *   `./generated`) : ne jamais les retoucher à la main. Ceux d'un domaine
 *   s'importent de leur fichier (`@tentacle-tv/core/generated/…`).
 *
 * Les habits vivent là où est leur plateforme : `@tentacle-tv/core-native`
 * (React Native) ; Node charge le module wasm lui-même (`core/tools/probe-node.mjs`).
 * Le client web n'a pas d'habit : il reste en React, sans moteur dans la page.
 */
export { ask, createCoreDoor } from "./door";
export type { AnswerOf, CoreDoor, CoreEvent, CoreHabit, CoreResult, CoreStartFailure, CoreStartResult } from "./door";
export { memoryHostStorage } from "./hostServices";
export type { HostServices, HostStorage } from "./hostServices";

export type { Answer } from "./generated/Answer";
export type { DeviceInfo } from "./generated/DeviceInfo";
export type { Platform } from "./generated/Platform";
export type { TextCollation } from "./generated/TextCollation";
export type { TextSensitivity } from "./generated/TextSensitivity";
export type { Intent } from "./generated/Intent";
export type { Reply } from "./generated/Reply";
export type { StartConfig } from "./generated/StartConfig";
