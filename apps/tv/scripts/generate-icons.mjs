/**
 * Écrit `src/redesign/icons/glyphs.generated.ts` : les tracés Phosphor (licence
 * MIT) des pictogrammes de l'app TV, sous les noms qu'elle emploie. La source
 * est le paquet du web (`@phosphor-icons/react`), à sa version figée.
 *
 *   node apps/tv/scripts/generate-icons.mjs
 *
 * `[dessin au repos, dessin plein]`. Le repos est le trait « regular » ; les
 * petits signes (coche, chevrons, croix) prennent « bold », les commandes du
 * lecteur « fill », comme l'artefact.
 */
import { createRequire } from "node:module";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { readFileSync, writeFileSync } from "node:fs";

const here = dirname(fileURLToPath(import.meta.url));
const require = createRequire(join(here, "../../web/package.json"));
const root = join(dirname(require.resolve("@phosphor-icons/react")), "..");
const { version } = JSON.parse(readFileSync(join(root, "package.json"), "utf8"));

/** Nom de l'app → nom Phosphor, et la graisse du repos si ce n'est pas « regular ». */
const NAMES = {
  search: ["MagnifyingGlass"], home: ["House"], tv: ["Television"], film: ["FilmSlate"], filmStrip: ["FilmStrip"],
  sparkles: ["Sparkle"], bookmark: ["BookmarkSimple"], heart: ["Heart"], heartFilled: ["Heart", "fill"], tag: ["Tag"],
  eye: ["Eye"], eyeOff: ["EyeSlash"], settings: ["Gear"], play: ["Play", "fill"], playOutline: ["Play"], pause: ["Pause", "fill"], plus: ["Plus", "bold"],
  minus: ["Minus", "bold"], check: ["Check", "bold"], watched: ["CheckCircle"], dot: ["Dot", "fill"], starOutline: ["Star"], star: ["Star", "fill"],
  info: ["Info"], close: ["X", "bold"], chevronLeft: ["CaretLeft", "bold"], chevronRight: ["CaretRight", "bold"],
  chevronDown: ["CaretDown", "bold"], chevronUp: ["CaretUp", "bold"], moveVertical: ["ArrowsDownUp"], circleDot: ["RadioButton"],
  panelLeft: ["SidebarSimple"], trailer: ["MonitorPlay"], user: ["User"], list: ["ListDashes"], playlist: ["Playlist"],
  replay: ["ArrowCounterClockwise", "bold"], forward: ["ArrowClockwise", "bold"], fastForward: ["FastForward", "fill"],
  rewind: ["Rewind", "fill"], skipNext: ["SkipForward", "fill"], skipPrevious: ["SkipBack", "fill"], stop: ["Stop", "fill"],
  subtitles: ["Subtitles"], audio: ["SpeakerHigh"], muted: ["SpeakerSlash"], mic: ["Microphone"], backspace: ["Backspace"],
  sliders: ["SlidersHorizontal"], sort: ["SortDescending"], funnel: ["Funnel"], filterOff: ["FunnelX"], globe: ["Globe"],
  wifiOff: ["WifiSlash"], logout: ["SignOut"], login: ["SignIn"], lock: ["Lock"], key: ["Key"], server: ["HardDrives"],
  refresh: ["ArrowClockwise", "bold"], layers: ["Stack"], phone: ["DeviceMobile"], alert: ["Warning"], message: ["ChatText"],
  droplet: ["Drop"], playCircle: ["PlayCircle"], clock: ["Clock"], gauge: ["Gauge"], history: ["ClockCounterClockwise"],
  xCircle: ["XCircle"], inbox: ["Tray"], inboxIn: ["TrayArrowDown"], hourglass: ["Hourglass"], users: ["UsersThree"],
  userGear: ["UserGear"], userPlus: ["UserPlus"], image: ["ImageSquare"], trash: ["Trash"], shield: ["ShieldCheck"],
  envelope: ["EnvelopeSimple"], translate: ["Translate"], palette: ["Palette"], rows: ["Rows"], file: ["FileText"],
  shuffle: ["Shuffle"], calendar: ["CalendarBlank"], compass: ["Compass"], bell: ["Bell"], books: ["Books"], prohibit: ["Prohibit"],
  pencil: ["PencilSimple"], arrowUp: ["ArrowUp", "bold"], arrowDown: ["ArrowDown", "bold"], arrowLeft: ["ArrowLeft", "bold"],
  arrowRight: ["ArrowRight", "bold"], cardSize: ["ArrowsOutSimple"], imageOff: ["ImageBroken"],
};

/** Les tracés d'un dessin : une seule forme quand elles se suivent, `d` mis bout à bout. */
function drawing(node, into = []) {
  if (!node || typeof node !== "object") return into;
  if (Array.isArray(node)) node.forEach((child) => drawing(child, into));
  else if (node.type === "path") into.push(node.props.d);
  else if (typeof node.type === "string") throw new Error(`Forme inattendue : ${node.type}`);
  else drawing(node.props?.children, into);
  return into;
}

const lines = [];
for (const [name, [source, weight = "regular"]] of Object.entries(NAMES)) {
  const weights = (await import(pathToFileURL(join(root, `dist/defs/${source}.es.js`)).href)).default;
  const at = (w) => drawing(weights.get(w)).join("");
  lines.push(`  ${name}: ["${at(weight)}", "${at("fill")}"],`);
}

writeFileSync(
  join(here, "../src/redesign/icons/glyphs.generated.ts"),
  `// Écrit par \`apps/tv/scripts/generate-icons.mjs\` : ne se retouche pas à la main.
// Phosphor Icons ${version} (https://phosphoricons.com), licence MIT, Copyright (c) 2020 Phosphor Icons.
// Grille 256 : [dessin au repos, dessin plein].
export const GLYPHS = {
${lines.join("\n")}
} as const satisfies Record<string, readonly [string, string]>;
`,
);
console.log(`${lines.length} pictogrammes, Phosphor ${version}`);
