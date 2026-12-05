/**
 * Octave — « À suivre » : le titre en cours, puis les DEUX files dans l'ordre
 * réel de lecture — la file d'attente de l'utilisateur (« Lire ensuite »,
 * « Ajouter à la file d'attente »), puis la suite du contexte (« Suite de
 * l'album »…), règle partagée `queueFiles.ts`. Chaque entrée se lit, monte,
 * descend ou se retire au clavier comme à la souris, et se GLISSE par sa poignée
 * à sa place DANS sa file (`useRowDrag`, le glisser des playlists) — jamais un
 * glisser seul : les flèches restent, dans un PLATEAU qui paraît au survol et au
 * focus par-dessus la fin de la ligne (il ne réserve plus de place : le titre
 * se lit en entier au repos).
 * Le panneau n'est MONTÉ qu'ouvert (rien à composer fermé) ; c'est un îlot
 * à l'encre de panneau, le titre en cours à la teinte franche.
 */

import { memo, useCallback, useMemo, useRef, type CSSProperties, type RefObject } from "react";
import { CaretDownIcon as ChevronDown } from "@phosphor-icons/react/dist/csr/CaretDown";
import { CaretUpIcon as ChevronUp } from "@phosphor-icons/react/dist/csr/CaretUp";
import { XIcon as X } from "@phosphor-icons/react/dist/csr/X";
import { useTranslation } from "react-i18next";
import { type QueueItem, queueActions, queueContextTitleKey, queueSections } from "@tentacle-tv/shared/octave";
import { Artwork } from "../components/Artwork";
import { AvailabilityMark } from "../components/AvailabilityMark";
import { TrackMenu } from "../components/TrackMenu";
import { AlbumLink, ArtistLinks } from "../components/TrackLinks";
import { useTrackActions, type TrackActions } from "../actions/useTrackActions";
import { useOctavePlayer, usePlayerSelector } from "../player/OctavePlayerProvider";
import { SelectCell } from "../components/SelectCell";
import { UnplayableMark } from "../components/UnplayableMark";
import { SuggestedMark } from "../components/SuggestedMark";
import { SelectionBar } from "../actions/selection/SelectionBar";
import { clickGesture, orderedKeys, type SelectGesture } from "@tentacle-tv/shared/octave";
import { useTrackPlayability } from "@tentacle-tv/api-client";
import { useListSelection } from "../actions/selection/useListSelection";
import { NowSwell } from "../motion/NowSwell";
import { DragHandle, type HandleSlot } from "../listOrder/DragHandle";
import { useRowDrag } from "../listOrder/useRowDrag";
import { rowShift } from "@tentacle-tv/shared/octave";

/** La hauteur FIXE d'une entrée (pochette 40 + marges) : le glisser sait où tombe chacune. */
const ENTRY_HEIGHT = 52;

const small =
  "octave-press flex h-8 w-8 cursor-pointer items-center justify-center rounded-full text-content-tertiary hover:bg-octave-hover hover:text-content-primary disabled:opacity-30 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-line-focus";

interface EntrySelection {
  selected: boolean;
  selecting: boolean;
  onSelect: (uid: string, gesture: SelectGesture) => void;
}

interface QueueEntryProps {
  item: QueueItem;
  index: number;
  count: number;
  current: boolean;
  actions: TrackActions;
  selection?: EntrySelection;
  handle?: HandleSlot;
  style?: CSSProperties;
}

/** Pendant un glisser, seules les entrées qui bougent se redessinent (les gestes de la poignée suivent le rang). */
const sameEntry = (a: QueueEntryProps, b: QueueEntryProps) =>
  a.item === b.item &&
  a.index === b.index &&
  a.count === b.count &&
  a.current === b.current &&
  a.actions === b.actions &&
  a.selection?.selected === b.selection?.selected &&
  a.selection?.selecting === b.selection?.selecting &&
  a.selection?.onSelect === b.selection?.onSelect &&
  a.handle?.lifted === b.handle?.lifted &&
  a.style?.transform === b.style?.transform &&
  a.style?.transition === b.style?.transition;

const QueueEntry = memo(function QueueEntry({ item, index, count, current, actions, selection, handle, style }: QueueEntryProps) {
  const { t } = useTranslation("music");
  const player = useOctavePlayer();
  const track = item.track;
  const tone = handle?.lifted
    ? "relative z-10 bg-[var(--oc-ink-menu)] shadow-[var(--oc-shadow-menu)]"
    : current
      ? "bg-octave-accent-soft"
      : selection?.selected
        ? "bg-octave-selected"
        : "hover:bg-octave-hover";
  // Un titre illisible reste dans la file, grisé : la file le saute, le cliquer le dit (`trackPlayability.ts`).
  const playability = useTrackPlayability(track);
  const locked = playability.greyed;
  return (
    <li className={`group relative flex shrink-0 items-center gap-2 rounded-[10px] px-1.5 ${tone}`} style={{ height: ENTRY_HEIGHT, ...style }}>
      {handle && <DragHandle slot={handle} />}
      {selection && (
        <SelectCell cell={false} title={track.title} selected={selection.selected} selecting={selection.selecting} onSelect={(g) => selection.onSelect(item.uid, g)} />
      )}
      {/* Toute l'entrée lit le titre (un bouton qui la couvre) ; artistes et album, posés dessus, mènent à leur page. */}
      <div className="relative flex min-w-0 flex-1 items-center gap-3">
        <button
          type="button"
          disabled={current}
          aria-pressed={selection ? selection.selected : undefined}
          // Maj-clic, Cmd/Ctrl-clic choisissent ; en sélection, un clic coche (il ne saute plus au titre).
          onClick={(e) => {
            const gesture = selection ? clickGesture(e, selection.selecting) : "play";
            if (gesture === "play") queueActions.jumpTo(player, item.uid);
            else selection?.onSelect(item.uid, gesture);
          }}
          onPointerDown={() => player.prefetch([track], "press")}
          aria-label={t("track.play", { title: track.title })}
          className="absolute inset-0 cursor-pointer rounded-[10px] disabled:cursor-default focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-line-focus"
        />
        <Artwork url={track.artworkUrl} className={`pointer-events-none h-10 w-10${locked ? " opacity-45 grayscale" : ""}`} />
        <span className="pointer-events-none min-w-0">
          <span className={`block truncate text-sm font-medium ${current ? "text-octave-accent-text" : locked ? "text-content-secondary" : "text-content-primary"}`}>{track.title}</span>
          <span className="flex items-center gap-1.5 truncate text-xs text-content-tertiary">
            {locked ? <UnplayableMark reason={playability.reason} /> : <AvailabilityMark availability={track.availability} />}
            {item.suggested && !locked && <SuggestedMark />}
            <span className="pointer-events-auto relative truncate">
              <ArtistLinks track={track} />
              {track.album && (
                <>
                  {" · "}
                  <AlbumLink track={track} />
                </>
              )}
            </span>
          </span>
        </span>
        {current && <NowSwell className="pointer-events-none ml-auto mr-1 h-4 w-4 text-octave-accent-text" />}
      </div>
      {/* Le titre de la file s'ajoute à une playlist, ou s'en retire, comme partout (25/10). */}
      <TrackMenu track={track} actions={actions} visible={current ? "always" : "hover"} />
      {!current && (
        <div className="absolute right-10 top-1/2 z-[1] flex -translate-y-1/2 items-center rounded-full bg-[var(--oc-ink-menu)] p-0.5 opacity-0 shadow-[var(--oc-shadow-menu)] transition-opacity duration-150 pointer-events-none focus-within:pointer-events-auto focus-within:opacity-100 group-hover:pointer-events-auto group-hover:opacity-100">
          <button type="button" className={small} disabled={index === 0} aria-label={t("queue.moveUp")} onClick={() => queueActions.move(player, item.uid, index - 1)}>
            <ChevronUp className="h-4 w-4" aria-hidden />
          </button>
          <button type="button" className={small} disabled={index === count - 1} aria-label={t("queue.moveDown")} onClick={() => queueActions.move(player, item.uid, index + 1)}>
            <ChevronDown className="h-4 w-4" aria-hidden />
          </button>
          <button type="button" className={small} aria-label={t("queue.remove")} onClick={() => queueActions.remove(player, item.uid)}>
            <X className="h-4 w-4" aria-hidden />
          </button>
        </div>
      )}
    </li>
  );
}, sameEntry);

const sectionTitle = "oc-eyebrow px-2 pb-1.5";

/** Une des deux files : son titre (et son geste), puis ses entrées ; les déplacements restent dans SA file. */
function QueueSection({ title, items, actions, selection, action, scroller }: {
  title: string;
  items: readonly QueueItem[];
  actions: TrackActions;
  selection: { selected: ReadonlySet<string>; selecting: boolean; onSelect: (uid: string, gesture: SelectGesture) => void };
  action?: { label: string; aria: string; run: () => void };
  scroller: RefObject<HTMLDivElement | null>;
}) {
  const player = useOctavePlayer();
  const onMove = useCallback((from: number, to: number) => {
    const item = items[from];
    if (item) queueActions.move(player, item.uid, to);
  }, [items, player]);
  const scrollElement = useCallback(() => scroller.current, [scroller]);
  const { drag, handleProps } = useRowDrag(items.length, onMove, scrollElement, ENTRY_HEIGHT);
  if (items.length === 0) return null;
  return (
    <section className="pt-5">
      <div className="flex items-center justify-between pr-1">
        <h3 className={sectionTitle}>{title}</h3>
        {action && (
          <button type="button" onClick={action.run} aria-label={action.aria} className="-mt-1.5 cursor-pointer rounded-full px-2.5 py-1 text-xs font-semibold text-content-secondary transition-colors duration-150 hover:bg-octave-hover hover:text-content-primary focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-line-focus">
            {action.label}
          </button>
        )}
      </div>
      <ul className="flex flex-col">
        {items.map((item, i) => {
          const lifted = drag !== null && drag.from === i;
          const shift = drag === null ? 0 : lifted ? drag.offset : rowShift(i, drag.from, drag.over, ENTRY_HEIGHT);
          return (
            <QueueEntry
              key={item.uid}
              item={item}
              index={i}
              count={items.length}
              current={false}
              actions={actions}
              selection={{ selected: selection.selected.has(item.uid), selecting: selection.selecting, onSelect: selection.onSelect }}
              handle={{ index: i, title: item.track.title, blocked: null, lifted, props: handleProps(i) }}
              style={drag ? { transform: `translateY(${shift}px)`, transition: lifted ? "none" : "transform 160ms var(--oc-ease-out)" } : undefined}
            />
          );
        })}
      </ul>
    </section>
  );
}

export const QueuePanel = memo(function QueuePanel({ onClose }: { onClose: () => void }) {
  const { t } = useTranslation("music");
  const player = useOctavePlayer();
  const queue = usePlayerSelector((s) => s.queue);
  const { current, userQueue, contextQueue } = useMemo(() => queueSections(queue), [queue]);
  const next = useMemo(() => [...userQueue, ...contextQueue], [userQueue, contextQueue]);
  const actions = useTrackActions();
  // La sélection multiple de « À suivre » (les deux files) : les gestes groupés, et « Retirer de la file ».
  const order = useMemo(() => next.map((i) => i.uid), [next]);
  const selection = useListSelection(order);
  const chosen = orderedKeys(order, selection.selected);
  const sectionSelection = { selected: selection.selected, selecting: selection.selecting, onSelect: selection.select };
  const scroller = useRef<HTMLDivElement>(null);
  return (
    <aside aria-label={t("queue.title")} className="flex h-full flex-col">
      <div className="flex items-center justify-between px-4 pb-2 pt-4">
        <h2 className="oc-heading text-lg text-content-primary">{t("queue.upNext")}</h2>
        <button type="button" onClick={onClose} aria-label={t("queue.close")} className={small}>
          <X className="h-4 w-4" aria-hidden />
        </button>
      </div>
      <div ref={scroller} className="flex-1 overflow-y-auto overscroll-contain px-2 pb-4">
        {current && (
          <>
            <h3 className={`${sectionTitle} pt-2`}>{t("queue.nowPlaying")}</h3>
            <ul>
              <QueueEntry item={current} index={-1} count={0} current actions={actions} />
            </ul>
          </>
        )}
        <QueueSection
          title={t("queue.userQueue")}
          items={userQueue}
          actions={actions}
          selection={sectionSelection}
          action={{ label: t("queue.clear"), aria: t("queue.clearLabel"), run: () => queueActions.clearUserQueue(player) }}
          scroller={scroller}
        />
        <QueueSection title={t(queueContextTitleKey(queue.contextId))} items={contextQueue} actions={actions} selection={sectionSelection} scroller={scroller} />
        {next.length === 0 && <p className="px-2 pt-5 text-sm text-content-tertiary">{t("queue.empty")}</p>}
      </div>
      {selection.selecting && (
        <SelectionBar
          inQueue
          count={chosen.length}
          total={order.length}
          tracks={() => next.filter((i) => selection.selected.has(i.uid)).map((i) => i.track)}
          onClear={selection.clear}
          onSelectAll={selection.selectAll}
          onRemove={() => chosen.forEach((uid) => queueActions.remove(player, uid))}
          removeLabel={t("queue.remove")}
        />
      )}
    </aside>
  );
});
