import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { uiLanguage } from "@tentacle-tv/shared";
import { PAIRING_CHECK_KEY, PAIRING_CONTINUE_KEY, PAIRING_LANGUAGE_KEY, PAIRING_MANUAL_KEY, PAIRING_NEW_CODE_KEY } from "@tentacle-tv/tv-core";
import { PairingView, type JellyfinCode, type PairingStep, type ServerKind } from "../../../src/redesign/screens/pairing/PairingView";
import { patchBench } from "../control/benchRemote";
import type { BenchData } from "../data/benchData";
import {
  BENCH_PASSWORD, LOGIN_ERRORS, RELAY_CODE, SERVER_CODE, SERVER_ERRORS, TYPED_SERVER, activeCode, manualLogin, manualServer, relayCode, serverCode, successOf,
} from "../data/pairingModels";
import { DEV_SERVER } from "../data/settingsModels";
import type { BenchScene } from "./types";

/**
 * Le jumelage, étape par étape et état par état : le QR code du relais
 * (préparation, affiché, refusé, en échec, expiré), le serveur saisi à la main
 * (vide, vérification, les cinq erreurs), l'identifiant et le mot de passe
 * (vides, remplis, connexion en cours, chaque refus), le QR code du serveur,
 * « Bonsoir … ». Au banc, la pastille de la langue bascule la langue du banc.
 */

export function PairingScene({ step }: { step: PairingStep }) {
  const { i18n } = useTranslation();
  return <PairingView step={step} language={uiLanguage(i18n.language)} onChangeLanguage={(lang) => patchBench({ lang })} />;
}

/**
 * Le décompte TOURNE, comme dans l'app : un état neuf chaque seconde. Une scène
 * figée ne voit pas une vue qui se redessine sans fin.
 */
function CountingScene() {
  const [, setRemaining] = useState(272);
  useEffect(() => {
    const timer = setInterval(() => setRemaining((seconds) => Math.max(0, seconds - 1)), 1000);
    return () => clearInterval(timer);
  }, []);
  return <PairingScene step={relayCode(activeCode(RELAY_CODE))} />;
}

/** La vie d'un code : il se prépare, il s'affiche, il est refusé, un autre le remplace, le téléphone dit oui. */
function LiveScene() {
  const [at, setAt] = useState(0);
  useEffect(() => {
    const timers = [1500, 4500, 7500, 10500].map((ms, index) => setTimeout(() => setAt(index + 1), ms));
    return () => timers.forEach(clearTimeout);
  }, []);
  const steps: PairingStep[] = [
    relayCode({ status: "loading" }),
    relayCode(activeCode("K7M4PQ2X")),
    relayCode(activeCode("9XWT4H6R", true)),
    relayCode(activeCode(RELAY_CODE)),
    { kind: "success", title: "Bonsoir Nora", userName: "Nora" },
  ];
  return <PairingScene step={steps[at]} />;
}

const scene = (
  id: string,
  label: string,
  step: PairingStep | ((data: BenchData) => PairingStep),
  focusKeys: string[] = [PAIRING_NEW_CODE_KEY],
  settleMs = 1400,
  images?: BenchScene["images"],
): BenchScene => ({
  id: `jumelage/${id}`,
  group: "Jumelage",
  label,
  focusKeys,
  settleMs,
  images,
  render: (data) => <PairingScene step={typeof step === "function" ? step(data) : step} />,
});

const serverError = (id: keyof typeof SERVER_ERRORS, label: string) =>
  scene(`serveur-erreur-${id}`, label, manualServer(SERVER_ERRORS[id].url, { error: SERVER_ERRORS[id].error }), ["pairing:url", PAIRING_CHECK_KEY]);

/** Un refus de la connexion : l'identifiant reste, le mot de passe est vidé. */
const loginError = (id: string) =>
  scene(
    `identifiants-erreur-${id}`,
    `Identifiants — ${LOGIN_ERRORS[id].label}`,
    (data) => manualLogin(DEV_SERVER, { username: data.snapshot.account, error: LOGIN_ERRORS[id].error }),
    ["pairing:password", "pairing:signIn"],
  );

/** Un Jellyfin en direct : les identifiants, son code Quick Connect au-dessus. */
const jellyfinLogin = (jellyfin: JellyfinCode, over: Parameters<typeof manualLogin>[1] = {}) =>
  manualLogin("http://192.168.1.20:8096", { jellyfin, ...over });

/** Le choix du serveur, là où le moteur sait se connecter en direct. */
function KindsScene({ kind, error }: { kind: ServerKind; error?: string }) {
  const [value, setValue] = useState(kind);
  const step = manualServer(value === "jellyfin" ? "192.168.1.20:8096" : "", error ? { error: { message: error } } : {});
  return <PairingView step={step} language="fr" serverKinds={{ value, onChange: setValue }} />;
}

const kinds = (id: string, label: string, kind: ServerKind, focusKeys: string[], error?: string): BenchScene => ({
  id: `jumelage/${id}`, group: "Jumelage", label, focusKeys, settleMs: 1400, render: () => <KindsScene kind={kind} error={error} />,
});

const live = (id: string, label: string, settleMs: number, render: BenchScene["render"]): BenchScene => ({
  id: `jumelage/${id}`, group: "Jumelage", label, focusKeys: [PAIRING_NEW_CODE_KEY], settleMs, render,
});

export const PAIRING_SCENES: BenchScene[] = [
  scene("chargement", "QR code — en préparation", relayCode({ status: "loading" })),
  scene("qr", "QR code — le jumelage (quatre signes)", relayCode(activeCode(RELAY_CODE)), [PAIRING_NEW_CODE_KEY, PAIRING_MANUAL_KEY, PAIRING_LANGUAGE_KEY]),
  live("decompte", "QR code — le décompte tourne", 4500, () => <CountingScene />),
  live("vie", "QR code — sa vie entière, jusqu'à « Bonsoir »", 1000, () => <LiveScene />),
  scene("qr-rapide", "QR code — la connexion rapide (huit signes)", relayCode(activeCode("K7M4PQ2X"))),
  scene("refus", "QR code — la demande refusée", relayCode(activeCode("9XWT4H6R", true))),
  scene("erreur", "QR code — le service ne répond pas", relayCode({ status: "error" })),
  scene("expire", "QR code — expiré", relayCode({ status: "expired", code: RELAY_CODE })),
  scene("serveur", "Serveur manuel — vide", manualServer(""), ["pairing:url", PAIRING_CHECK_KEY]),
  scene("serveur-verification", "Serveur manuel — vérification", manualServer(TYPED_SERVER, { checking: true }), [PAIRING_CHECK_KEY]),
  serverError("url", "Serveur manuel — URL invalide"),
  serverError("delai", "Serveur manuel — délai dépassé"),
  serverError("api", "Serveur manuel — API introuvable"),
  serverError("http", "Serveur manuel — erreur HTTP"),
  serverError("injoignable", "Serveur manuel — injoignable"),
  scene("identifiants", "Identifiants — vides", manualLogin(DEV_SERVER), ["pairing:username", "pairing:password", "pairing:signIn", "pairing:useCode"]),
  scene(
    "identifiants-remplis",
    "Identifiants — remplis",
    (data) => manualLogin(DEV_SERVER, { username: data.snapshot.account, password: BENCH_PASSWORD }),
    ["pairing:password", "pairing:signIn"],
  ),
  scene(
    "identifiants-connexion",
    "Identifiants — connexion en cours",
    (data) => manualLogin(DEV_SERVER, { username: data.snapshot.account, signingIn: true }),
    ["pairing:signIn"],
  ),
  ...Object.keys(LOGIN_ERRORS).map(loginError),
  kinds("choix-tentacle", "Choix du serveur — Tentacle", "tentacle", ["pairing:kind:tentacle", "pairing:url"]),
  kinds("choix-jellyfin", "Choix du serveur — Jellyfin", "jellyfin", ["pairing:kind:jellyfin", PAIRING_CHECK_KEY]),
  kinds("choix-refus", "Choix du serveur — l'adresse ne répond pas", "jellyfin", ["pairing:url"], "Impossible de joindre le serveur. Vérifiez l'adresse et votre connexion réseau."),
  scene("jellyfin", "Jellyfin en direct — avec Quick Connect", jellyfinLogin({ status: "active", code: "482913", renewed: false }), ["pairing:username", "pairing:signIn"]),
  scene("jellyfin-renouvele", "Jellyfin en direct — le code d'avant a expiré", jellyfinLogin({ status: "active", code: "730254", renewed: true }), ["pairing:username"]),
  scene("jellyfin-attente", "Jellyfin en direct — un code arrive", jellyfinLogin({ status: "loading" }), ["pairing:username"]),
  scene("jellyfin-coupe", "Jellyfin en direct — Quick Connect coupé", jellyfinLogin({ status: "disabled" }), ["pairing:username"]),
  scene("jellyfin-refus", "Jellyfin en direct — mauvais mot de passe", jellyfinLogin({ status: "disabled" }, { username: "Nora", error: { message: "Le nom ou le mot de passe ne correspond pas. Vérifiez-les, puis réessayez." } }), ["pairing:password"]),
  scene("code-serveur", "QR code d'un serveur du réseau — six chiffres", serverCode(activeCode("482913"))),
  scene("code-serveur-jumelage", "QR code d'un serveur lointain et d'avant — quatre signes", serverCode(activeCode(SERVER_CODE), { kind: "away", name: "tentacle.exemple.fr" })),
  scene("code-serveur-erreur", "QR code d'un serveur — erreur", serverCode({ status: "error" })),
  scene("succes", "« Bonsoir … »", successOf, [PAIRING_CONTINUE_KEY], 1500, (data) => {
    const step = successOf(data);
    return step.kind === "success" && step.avatarUri ? [step.avatarUri] : [];
  }),
  scene("succes-long", "« Bonsoir … » — un nom très long, sans photo", { kind: "success", title: "Bonsoir Marie-Antoinette de Saint-Exupéry", userName: "Marie-Antoinette de Saint-Exupéry" }, [PAIRING_CONTINUE_KEY], 1500),
];
