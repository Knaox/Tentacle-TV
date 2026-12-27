/**
 * CE QUE FAIT LE LECTEUR, raconté au moteur (`sessionReport`) : des faits, jamais une décision. Un bord (pause, attente,
 * première image, fin) part aussitôt ; la position, seule, quatre fois par seconde au plus. Rien ne se redit.
 *
 * Un raconteur par séance ; `open` le remet à zéro pour l'ouverture suivante, et ce qu'un lecteur dit encore de la
 * précédente s'écarte à son numéro.
 */
import type { PlayerFacts } from "@tentacle-tv/core/generated/PlayerFacts";
import type { PlayerFault } from "@tentacle-tv/core/generated/PlayerFault";
import type { PlayerNotice } from "@tentacle-tv/core/generated/PlayerNotice";
import type { PlayerReport } from "@tentacle-tv/core/generated/PlayerReport";
import type { PlayerTracks } from "@tentacle-tv/core/generated/PlayerTracks";

const POSITION_EVERY_MS = 250;

const OPENING: PlayerFacts = {
  phase: "loading", started: false, paused: false, buffering: true, seeking: false,
  positionSeconds: null, durationSeconds: null, inputBps: 0, fault: null,
};

export type TellReport = (report: PlayerReport) => void;

export class Teller {
  private load = 0;
  private facts: PlayerFacts = OPENING;
  private tracks: PlayerTracks | null = null;
  private told = { edge: "", tracks: "", at: 0 };
  private late: ReturnType<typeof setTimeout> | null = null;

  /** L'écran suit les bords, lui aussi : image là, attente, fin. */
  onEdge: ((facts: Readonly<PlayerFacts>) => void) | null = null;

  constructor(private readonly send: TellReport, private readonly now: () => number = Date.now) {}

  /** Une ouverture commence : ce qui a été dit de la précédente ne vaut plus. */
  open(load: number, paused: boolean): void {
    this.hush();
    this.load = load;
    this.facts = { ...OPENING, paused };
    this.tracks = null;
    this.told = { edge: "", tracks: "", at: 0 };
  }

  current(): Readonly<PlayerFacts> {
    return this.facts;
  }

  /** Un changement, et les faits ponctuels arrivés avec lui. `load` : l'ouverture dont le lecteur parle. */
  tell(load: number, change: Partial<PlayerFacts>, ...notices: PlayerNotice[]): void {
    if (load !== this.load || load === 0) return;
    this.facts = { ...this.facts, ...change };
    // De quand elle est : une salle « Regarder ensemble » compare des positions, pas l'heure où elles arrivent.
    if (change.positionSeconds != null) this.facts.sample = { positionSeconds: change.positionSeconds, atMs: this.now() };
    // Tout sauf ce qui coule : la position, la durée, le débit.
    const { positionSeconds: _position, durationSeconds: _duration, inputBps: _input, sample: _sample, ...edges } = this.facts;
    const edge = JSON.stringify(edges);
    if (notices.length > 0 || edge !== this.told.edge) {
      this.report(edge, notices);
      this.onEdge?.(this.facts);
      return;
    }
    const wait = this.told.at + POSITION_EVERY_MS - this.now();
    if (wait <= 0) this.report(edge, notices);
    else this.late ??= setTimeout(() => { this.late = null; this.report(edge, []); }, wait);
  }

  listed(load: number, tracks: PlayerTracks): void {
    if (load !== this.load || load === 0) return;
    const text = JSON.stringify(tracks);
    if (text === this.told.tracks) return;
    this.told.tracks = text;
    this.tracks = tracks;
    this.send({ load, facts: null, tracks, notices: [] });
  }

  /** Une piste changée dans le lecteur : la liste ne bouge pas, celle qu'on entend ou qu'on lit, si. */
  picked(load: number, change: Partial<Pick<PlayerTracks, "audioOn" | "subtitleOn">>): void {
    if (this.tracks) this.listed(load, { ...this.tracks, ...change });
  }

  notice(load: number, notice: PlayerNotice): void {
    this.tell(load, {}, notice);
  }

  failed(load: number, fault: PlayerFault): void {
    this.tell(load, { phase: "failed", fault });
  }

  /** La séance se ferme : plus rien ne part. */
  close(): void {
    this.hush();
    this.load = 0;
  }

  private report(edge: string, notices: PlayerNotice[]): void {
    this.hush();
    this.told.edge = edge;
    this.told.at = this.now();
    this.send({ load: this.load, facts: this.facts, tracks: null, notices });
  }

  private hush(): void {
    if (this.late) clearTimeout(this.late);
    this.late = null;
  }
}
