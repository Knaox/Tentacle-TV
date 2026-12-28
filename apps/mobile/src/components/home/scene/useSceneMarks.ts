import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { useIsFocused } from "@react-navigation/native";
import { useCoreGesture } from "@tentacle-tv/api-client";
import type { CardStatusKind } from "@tentacle-tv/core/generated/CardStatusKind";
import type { HomeSceneModel } from "@tentacle-tv/core/generated/HomeSceneModel";
import type { SceneTitle } from "@tentacle-tv/core/generated/SceneTitle";
import { toast } from "@/kit/shell";

const TOGGLE = { watchlist: "watchlist", favorite: "favorite", watched: "played" } as const satisfies Record<CardStatusKind, string>;

interface Press {
  title: SceneTitle;
  kind: CardStatusKind;
  on: boolean;
}

/**
 * Ma liste, favori, vu, depuis la scène. L'état bascule tout de suite, le moteur l'écrit, un refus le rend.
 *
 * Rien ne bouge sous le doigt : « vu » retire un titre des reprises, donc de la scène qui le montre. Elle garde la
 * photographie d'avant le geste tant qu'on reste sur ce titre ; glisser vers un autre, ou quitter l'accueil, la lâche.
 */
export function useSceneMarks(served: HomeSceneModel, page: string | null) {
  const { t } = useTranslation();
  const focused = useIsFocused();
  const [photo, setPhoto] = useState<HomeSceneModel | null>(null);
  const [marks, setMarks] = useState<Record<string, boolean>>({});
  const release = useCallback(() => {
    setPhoto(null);
    setMarks((was) => (Object.keys(was).length ? {} : was));
  }, []);
  const settled = useRef(page);
  useEffect(() => {
    if (settled.current === page && focused) return;
    settled.current = page;
    release();
  }, [page, focused, release]);

  const latest = useRef(served);
  latest.current = photo ?? served;
  const gesture = useCoreGesture({
    ask: ({ title, kind, on }: Press) => ({
      domain: "library", type: "setUserData", toggle: TOGGLE[kind], on,
      // Un épisode : c'est sa série qu'on met dans Ma liste ou qu'on aime.
      itemId: kind === "watched" ? title.id : title.card.listTargetId,
    }),
    refused: (_code, { title, kind, on }: Press) => {
      setMarks((was) => ({ ...was, [`${title.id}:${kind}`]: !on }));
      toast({ text: t("homeMobile:refused"), icon: "warning_circle-regular" });
    },
  });
  const { run } = gesture;
  const press = useCallback((title: SceneTitle, kind: CardStatusKind, on: boolean) => {
    setPhoto((was) => was ?? latest.current);
    setMarks((was) => ({ ...was, [`${title.id}:${kind}`]: on }));
    void run({ title, kind, on });
  }, [run]);

  const is = useCallback((title: SceneTitle, kind: CardStatusKind) => (
    marks[`${title.id}:${kind}`] ?? title.card.markers.statuses.includes(kind)
  ), [marks]);
  // Un titre que la relecture a encore se montre dans sa dernière version ; celui qu'elle a perdu, tel qu'il était.
  const model = useMemo(() => (photo ? held(photo, served) : served), [photo, served]);
  return { model, is, press };
}

function held(photo: HomeSceneModel, served: HomeSceneModel): HomeSceneModel {
  const known = new Map([...served.titles, ...served.resume].map((title) => [title.id, title]));
  const fresh = (list: SceneTitle[]) => list.map((title) => known.get(title.id) ?? title);
  return { ...photo, titles: fresh(photo.titles), resume: fresh(photo.resume) };
}
