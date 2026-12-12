import { useState } from "react";
import { useTranslation } from "react-i18next";
import { wtMemberStatus, wtMemberStatusLabelKey, type WtInviteDto, type WtMemberDto, type WtMemberStatus } from "@tentacle-tv/shared";
import { getBackendBase } from "../lib/backendBase";
import { wtAvatarColor } from "./wtAvatarColors";

/** Watch Together — briques partagées : avatar, ligne membre, ligne invitation. */

/**
 * L'initiale d'un nom : sa première LETTRE ou son premier chiffre, en majuscule ; à défaut (un
 * nom fait d'emojis), son premier caractère entier. `charAt(0)` coupait un emoji en deux — un
 * « ? » dans un losange pour « 🦑Poulpy🦑 ».
 */
export function avatarInitial(name: string): string {
  const chars = Array.from(name.trim());
  const letter = chars.find((c) => c.toLowerCase() !== c.toUpperCase() || /[0-9]/.test(c));
  return (letter ?? chars[0] ?? "?").toUpperCase();
}

/** L'adresse de la photo d'un compte ; le repère (`avatarTag` du serveur) la fait changer avec la photo. */
export function avatarUrl(userId: string, imageTag?: string): string {
  const base = getBackendBase().replace(/\/$/, "");
  const tag = imageTag ? `&tag=${encodeURIComponent(imageTag)}` : "";
  return `${base}/api/jellyfin/Users/${userId}/Images/Primary?maxWidth=64&quality=90${tag}`;
}

/** L'anneau de l'avatar : l'état du membre (règle partagée, `wtMemberStatus`). */
export type WtAvatarStatus = WtMemberStatus;

const STATUS_RING: Record<Exclude<WtAvatarStatus, "none">, string> = {
  watching: "#34d399",
  buffering: "#fbbf24",
  error: "#f87171",
  offline: "rgba(255,255,255,0.25)",
};

// Couleurs volontairement en dur : WtAvatar est partagé avec des contextes
// toujours sombres (overlay lecteur, bulle/toasts de chat flottants) où le
// texte doit rester blanc quel que soit le thème — un token clair y casserait
// le contraste.
export function WtAvatar({
  userId, name, hasAvatar = true, imageTag, size = 32, status = "none",
}: {
  userId: string;
  name: string;
  hasAvatar?: boolean;
  /** Le repère de la photo (`avatarTag`) ; absent d'un serveur d'avant. */
  imageTag?: string;
  size?: number;
  status?: WtAvatarStatus;
}) {
  const [failed, setFailed] = useState(false);
  const showImage = hasAvatar && !failed;
  const ring = status !== "none" ? STATUS_RING[status] : "rgba(255,255,255,0.15)";
  const dimmed = status === "offline";
  return (
    <div
      className={`relative flex shrink-0 items-center justify-center overflow-hidden rounded-full font-semibold text-white ${status === "buffering" ? "animate-pulse" : ""}`}
      style={{
        width: size,
        height: size,
        fontSize: size * 0.42,
        background: showImage ? "rgba(255,255,255,0.08)" : wtAvatarColor(name),
        boxShadow: `0 0 0 2px ${ring}`,
        opacity: dimmed ? 0.45 : 1,
      }}
      title={name}
    >
      {showImage ? (
        <img
          src={avatarUrl(userId, imageTag)}
          alt={name}
          className="h-full w-full object-cover"
          onError={() => setFailed(true)}
        />
      ) : (
        avatarInitial(name)
      )}
    </div>
  );
}

/** Couleur de l'écart mesuré : vert sous 50 ms, ambre sous 200, rouge au-delà. */
function driftTone(ms: number): string {
  const abs = Math.abs(ms);
  return abs <= 50 ? "text-status-success-fg" : abs <= 200 ? "text-status-warning-fg" : "text-status-error-fg";
}

/** Signe explicite : « +40 » en avance, « −40 » en retard. */
function signed(ms: number): string {
  return ms > 0 ? `+${ms}` : ms < 0 ? `−${Math.abs(ms)}` : "0";
}

/** L'état d'un membre — la règle partagée avec le mobile. */
export const memberStatus = wtMemberStatus;

export function MemberRow({
  member, isSelf, canKick, onKick,
}: {
  member: WtMemberDto;
  isSelf: boolean;
  canKick: boolean;
  onKick: () => void;
}) {
  const { t } = useTranslation("watchTogether");
  const status = memberStatus(member);
  const statusLabel = t(wtMemberStatusLabelKey(member));

  return (
    <div className="flex items-center gap-3 px-4 py-2.5">
      <WtAvatar userId={member.userId} name={member.username} hasAvatar={member.hasAvatar} imageTag={member.avatarTag} status={status} />
      <div className="min-w-0 flex-1">
        <div className="flex items-center gap-2">
          <span className="truncate text-sm font-medium text-content-primary">
            {member.username}{isSelf ? ` (${t("you")})` : ""}
          </span>
          {member.isHost && (
            <span className="chip chip-accent h-5 px-1.5 text-[10px] uppercase tracking-wide">{t("host")}</span>
          )}
        </div>
        <span className="text-xs text-content-tertiary">{statusLabel}</span>
        {/* L'écart mesuré par sa balise (wt:tick) : la synchro rendue visible.
            Pas de flou ni d'animation — un chiffre, une couleur. */}
        {member.inPlayback && member.driftMs !== undefined && (
          <span
            className={`ml-2 text-[10px] font-semibold tabular-nums ${driftTone(member.driftMs)}`}
            aria-label={t("driftBadgeAria", { ms: signed(member.driftMs) })}
            title={t("driftBadgeAria", { ms: signed(member.driftMs) })}
          >
            {t("driftBadge", { ms: signed(member.driftMs) })}
          </span>
        )}
      </div>
      {canKick && !isSelf && (
        <button
          type="button"
          onClick={onKick}
          title={t("kick")}
          className="btn btn-sm btn-ghost !text-status-error-fg hover:!bg-danger-surface"
        >
          {t("kick")}
        </button>
      )}
    </div>
  );
}

export function InviteRow({
  invite, onRespond, busy,
}: {
  invite: WtInviteDto;
  onRespond: (accept: boolean) => void;
  busy: boolean;
}) {
  const { t } = useTranslation("watchTogether");
  return (
    <div className="px-4 py-3">
      <p className="text-sm text-content-secondary">
        {invite.itemName
          ? t("invitedByWithItem", { name: invite.fromUsername, title: invite.itemName })
          : t("invitedBy", { name: invite.fromUsername })}
      </p>
      <div className="mt-2 flex gap-2">
        <button
          type="button"
          onClick={() => onRespond(true)}
          disabled={busy}
          className="btn btn-sm btn-solid"
        >
          {t("accept")}
        </button>
        <button
          type="button"
          onClick={() => onRespond(false)}
          disabled={busy}
          className="btn btn-sm btn-soft"
        >
          {t("decline")}
        </button>
      </div>
    </div>
  );
}
