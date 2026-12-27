/** Comment un titre arrive à l'écran de quelqu'un, du plus léger au plus lourd pour le serveur. Les mots sont ceux du bureau. */
import type { TagTone } from "@/kit";

export type Delivery = "direct" | "remux" | "audio" | "video" | "pending";

interface DeliveryWords {
  label: "directPlay" | "remux" | "audioTranscode" | "transcode" | "pending";
  short: "directPlayShort" | "remuxShort" | "audioTranscodeShort" | "transcodeShort" | "pendingShort";
  count: "countDirect" | "countRemux" | "countAudio" | "countVideo" | "countPending";
  hint: "directPlayHint" | "remuxHint" | "audioTranscodeHint" | "transcodeHint" | "pendingHint";
  tone: TagTone;
}

const DELIVERY: Record<Delivery, DeliveryWords> = {
  direct: { label: "directPlay", short: "directPlayShort", count: "countDirect", hint: "directPlayHint", tone: "plain" },
  remux: { label: "remux", short: "remuxShort", count: "countRemux", hint: "remuxHint", tone: "plain" },
  audio: { label: "audioTranscode", short: "audioTranscodeShort", count: "countAudio", hint: "audioTranscodeHint", tone: "warn" },
  video: { label: "transcode", short: "transcodeShort", count: "countVideo", hint: "transcodeHint", tone: "warn" },
  pending: { label: "pending", short: "pendingShort", count: "countPending", hint: "pendingHint", tone: "plain" },
};

/** Une sorte que cette version ne connaît pas se dit « en analyse » : elle ne casse pas la page. */
export const deliveryWords = (kind: string): DeliveryWords => DELIVERY[kind as Delivery] ?? DELIVERY.pending;
