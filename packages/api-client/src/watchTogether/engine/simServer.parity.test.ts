/**
 * Banc de parité du moteur de synchronisation — la DOUBLURE du serveur de
 * salle. Elle reprend, sans le réseau ni la base, les règles de
 * `apps/backend/src/services/watchTogether/` dont la précision dépend :
 * re-base de l'état (`touch`), reprise planifiée (`scheduleResume`,
 * `computeLead`), barrière « tous posés » (`openBarrier`, `confirmReady`),
 * et l'application des commandes (`sync.ts`). Pas d'arrivées, de décompte de
 * saut ni de « tous prêts » : le banc ne s'en sert pas.
 *
 * Le même modèle est écrit en Rust pour le banc de précision
 * (`core/crates/tentacle-core/src/watch_together/sim/`).
 */
import { describe, expect, it } from "vitest";
import {
  WT_PROTOCOL_VERSION, isStaleWtSeekToken, wtPositionTicksAt,
  type WtClientMessage, type WtRoomStateDto, type WtStateCause, type WtWaitCause,
} from "@tentacle-tv/shared";

const SCHEDULE_MIN_MS = 180;
const SCHEDULE_MARGIN_MS = 100;
const SCHEDULE_MAX_MS = 900;
const DEFAULT_RTT_MS = 250;

interface Member { userId: string; username: string; joinedAt: number; inPlayback: boolean; buffering: boolean; playbackError: boolean; protocolVersion: number; rttMs: number | null }
interface Barrier { id: number; cause: WtWaitCause; resumeOnRelease: boolean }

const clampTicks = (n: unknown): number => {
  const v = typeof n === "number" && Number.isFinite(n) ? Math.floor(n) : 0;
  return Math.min(Math.max(0, v), 1_000_000_000_000);
};

export class SimRoomServer {
  epoch = 1;
  paused = true;
  pauseReason: "user" | "buffering" | null = "buffering";
  waitCause: WtWaitCause | null = "buffering";
  positionTicks: number;
  stateAtServerTime: number;
  seekToken: string | null = null;
  barrierId = 1;
  barrier: Barrier | null = { id: 1, cause: "buffering", resumeOnRelease: true };
  readonly waitingFor = new Set<string>();
  readonly members = new Map<string, Member>();

  /** Une salle dont le titre vient d'être lancé à `startTicks` : elle attend ses lecteurs. */
  constructor(public itemId: string, userIds: string[], startTicks: number, now: number) {
    this.positionTicks = startTicks;
    this.stateAtServerTime = now;
    userIds.forEach((userId, index) => this.members.set(userId, {
      userId, username: `nom-${userId}`, joinedAt: now - 60_000 + index, inPlayback: false, buffering: false,
      playbackError: false, protocolVersion: 1, rttMs: null,
    }));
  }

  dto(): WtRoomStateDto {
    return {
      groupId: "g1", hostUserId: [...this.members.keys()][0], epoch: this.epoch, itemId: this.itemId, paused: this.paused,
      positionTicks: this.positionTicks, stateAtServerTime: this.stateAtServerTime, pauseReason: this.pauseReason,
      waitingForUserIds: [...this.waitingFor],
      members: [...this.members.values()].map((m, index) => ({
        userId: m.userId, username: m.username, hasAvatar: false, online: true, inPlayback: m.inPlayback, buffering: m.buffering,
        playbackError: m.playbackError, isHost: index === 0, joinedAt: m.joinedAt,
        ...(m.protocolVersion > 1 ? { protocolVersion: m.protocolVersion } : {}),
        ...(m.rttMs !== null ? { rttMs: m.rttMs } : {}),
      })),
      ...(this.barrier ? { barrierId: this.barrier.id } : {}),
      ...(this.waitCause ? { waitCause: this.waitCause } : {}),
      ...(this.seekToken ? { seekToken: this.seekToken } : {}),
    };
  }

  private hasFutureAnchor(now: number): boolean { return !this.paused && this.stateAtServerTime > now; }

  private touch(now: number, positionTicks?: number): void {
    if (positionTicks === undefined && this.hasFutureAnchor(now)) { this.epoch += 1; return; }
    this.positionTicks = positionTicks !== undefined ? positionTicks : wtPositionTicksAt(this, now);
    this.stateAtServerTime = now;
    this.epoch += 1;
  }

  private computeLead(): number {
    let slowest = 0;
    for (const m of this.members.values()) if (m.inPlayback) slowest = Math.max(slowest, m.rttMs ?? DEFAULT_RTT_MS);
    if (slowest === 0) slowest = DEFAULT_RTT_MS;
    return Math.min(SCHEDULE_MAX_MS, Math.max(SCHEDULE_MIN_MS, slowest + SCHEDULE_MARGIN_MS));
  }

  private scheduleResume(now: number, frozenTicks: number): void {
    this.paused = false;
    this.pauseReason = null;
    this.waitCause = null;
    this.positionTicks = frozenTicks;
    this.stateAtServerTime = now + this.computeLead();
    this.epoch += 1;
  }

  private clearBarrier(): void { this.barrier = null; this.waitCause = null; this.waitingFor.clear(); }

  private releaseBarrier(now: number): boolean {
    const resume = this.barrier?.resumeOnRelease ?? this.pauseReason === "buffering";
    this.clearBarrier();
    if (resume) { this.scheduleResume(now, this.positionTicks); return true; }
    this.pauseReason = "user";
    this.epoch += 1;
    return false;
  }

  private openBarrier(now: number, cause: WtWaitCause, targetTicks: number, waitFor: string[], resumeOnRelease: boolean): void {
    this.clearBarrier();
    this.barrierId += 1;
    this.positionTicks = targetTicks;
    this.stateAtServerTime = now;
    this.paused = true;
    this.pauseReason = resumeOnRelease ? "buffering" : "user";
    this.waitCause = cause;
    for (const userId of waitFor) this.waitingFor.add(userId);
    this.barrier = { id: this.barrierId, cause, resumeOnRelease };
    this.epoch += 1;
    if (this.waitingFor.size === 0) this.releaseBarrier(now);
  }

  /** Un membre est posé : `stale` si son « prêt » répond à une barrière remplacée. */
  private confirmReady(userId: string, now: number, barrierId?: number): { released: boolean; resumed: boolean; stale: boolean } {
    if (barrierId !== undefined && this.barrier && barrierId !== this.barrier.id) return { released: false, resumed: false, stale: true };
    this.waitingFor.delete(userId);
    if (this.waitingFor.size > 0) return { released: false, resumed: false, stale: false };
    if (!this.barrier && !(this.paused && this.pauseReason === "buffering")) return { released: false, resumed: false, stale: false };
    return { released: true, resumed: this.releaseBarrier(now), stale: false };
  }

  /** Déplace la salle de `deltaTicks` sans barrière : l'état saute, comme le posait un serveur d'avant. */
  jump(deltaTicks: number, now: number): void {
    this.touch(now, Math.max(0, wtPositionTicksAt(this, now) + deltaTicks));
  }

  /** Applique une commande : la cause à diffuser, ou `null` si elle est ignorée. */
  apply(userId: string, msg: WtClientMessage, now: number): WtStateCause | null {
    const member = this.members.get(userId);
    if (!member) return null;
    switch (msg.type) {
      case "wt:play": {
        if (!this.paused) return null;
        this.seekToken = null;
        if (this.barrier && !msg.force) {
          this.barrier.resumeOnRelease = true;
          this.pauseReason = "buffering";
          this.waitCause = "play";
          this.epoch += 1;
          return this.confirmReady(userId, now).resumed ? "schedule" : "play";
        }
        this.clearBarrier();
        this.scheduleResume(now, clampTicks(msg.positionTicks));
        return "play";
      }
      case "wt:pause": {
        if (this.paused && this.pauseReason === "user") return null;
        this.seekToken = null;
        if (this.barrier) { this.barrier.resumeOnRelease = false; this.pauseReason = "user"; }
        this.paused = true;
        this.pauseReason = "user";
        this.touch(now, clampTicks(msg.positionTicks));
        return "pause";
      }
      case "wt:seek": {
        if (msg.seekToken && isStaleWtSeekToken(msg.seekToken, this.seekToken)) return null;
        this.seekToken = msg.seekToken ?? null;
        const resume = !this.paused || (this.barrier?.resumeOnRelease ?? false);
        const participants = [...this.members.values()].filter((m) => m.inPlayback && m.protocolVersion >= WT_PROTOCOL_VERSION).map((m) => m.userId);
        this.openBarrier(now, "seek", clampTicks(msg.positionTicks), participants, resume);
        return "seek";
      }
      case "wt:setItem": {
        // Premier arrivé gagne ; tous rechargent, la salle attend ceux qui regardaient.
        if (msg.fromItemId !== this.itemId || msg.itemId === this.itemId) return null;
        this.itemId = msg.itemId;
        this.seekToken = null;
        const waitFor: string[] = [];
        for (const m of this.members.values()) {
          if (m.inPlayback) waitFor.push(m.userId);
          m.inPlayback = false;
          m.buffering = false;
          m.playbackError = false;
        }
        this.clearBarrier();
        this.barrierId += 1;
        this.paused = true;
        this.pauseReason = "buffering";
        this.waitCause = "buffering";
        this.barrier = { id: this.barrierId, cause: "buffering", resumeOnRelease: true };
        for (const waited of waitFor) this.waitingFor.add(waited);
        this.touch(now, clampTicks(msg.startPositionTicks ?? 0));
        return "setItem";
      }
      case "wt:playbackError": {
        if (msg.itemId !== this.itemId) return null;
        member.playbackError = true;
        member.buffering = false;
        member.inPlayback = false;
        const resumed = this.waitingFor.has(userId) && this.confirmReady(userId, now).resumed;
        if (!resumed) this.touch(now);
        return resumed ? "schedule" : "presence";
      }
      case "wt:buffering": {
        member.buffering = msg.buffering;
        if (msg.rttMs !== undefined) member.rttMs = msg.rttMs;
        if (msg.buffering) {
          if (!member.inPlayback) { this.touch(now); return "presence"; }
          if (this.barrier) { this.waitingFor.add(userId); this.touch(now); return "presence"; }
          const resume = !this.paused;
          if (resume) this.seekToken = null;
          const frozen = clampTicks(msg.positionTicks ?? wtPositionTicksAt(this, now));
          this.openBarrier(now, "buffering", resume ? frozen : this.positionTicks, [userId], resume);
          return resume ? "buffering" : "presence";
        }
        const loadedDuringSeek = msg.barrierId === undefined && member.protocolVersion >= WT_PROTOCOL_VERSION
          && this.barrier !== null && this.barrier.cause !== "buffering" && this.waitingFor.has(userId);
        if (loadedDuringSeek) { this.touch(now); return "presence"; }
        const { released, resumed, stale } = this.confirmReady(userId, now, msg.barrierId);
        if (stale) return null;
        if (!released) this.touch(now);
        return resumed ? "schedule" : "presence";
      }
      case "wt:presence": {
        if (msg.protocolVersion !== undefined) member.protocolVersion = msg.protocolVersion;
        if (msg.rttMs !== undefined) member.rttMs = msg.rttMs;
        member.inPlayback = msg.inPlayback && (msg.itemId === undefined || msg.itemId === this.itemId);
        if (member.inPlayback) { member.playbackError = false; this.touch(now); return "presence"; }
        member.buffering = false;
        const resumed = this.waitingFor.has(userId) && this.confirmReady(userId, now).resumed;
        if (!resumed) this.touch(now);
        return resumed ? "schedule" : "presence";
      }
      default:
        // Balises, refus, chat : rien qui déplace la salle.
        return null;
    }
  }
}

describe("banc de parité — doublure du serveur de salle", () => {
  it("attend ses lecteurs, planifie la reprise, puis pose une barrière sur un seek", () => {
    const server = new SimRoomServer("item-a", ["u1", "u2"], 600_000_000, 1_000);
    for (const userId of ["u1", "u2"]) {
      server.apply(userId, { type: "wt:presence", inPlayback: true, itemId: "item-a", protocolVersion: 2, rttMs: 60 }, 1_100);
      server.apply(userId, { type: "wt:buffering", buffering: true }, 1_100);
    }
    expect(server.dto().waitingForUserIds).toEqual(["u1", "u2"]);
    expect(server.apply("u1", { type: "wt:buffering", buffering: false, barrierId: 1 }, 2_000)).toBe("presence");
    expect(server.apply("u2", { type: "wt:buffering", buffering: false, barrierId: 1 }, 2_500)).toBe("schedule");
    // Aller-retour 60 ms + marge 100 ms, planché à 180 ms : reprise à 2 680.
    expect(server.dto()).toMatchObject({ paused: false, stateAtServerTime: 2_680, positionTicks: 600_000_000 });
    expect(server.apply("u1", { type: "wt:seek", positionTicks: 900_000_000, seekToken: "dev:1" }, 5_000)).toBe("seek");
    expect(server.dto()).toMatchObject({ paused: true, pauseReason: "buffering", waitCause: "seek", barrierId: 2, seekToken: "dev:1" });
    expect(server.apply("u1", { type: "wt:seek", positionTicks: 1, seekToken: "dev:1" }, 5_050)).toBeNull();
  });
});
