/** Les types du contrat des vues, tels que le moteur les rend : l'app n'en écrit aucun. */
export type { ExtViewAction as ViewAction } from "@tentacle-tv/core/generated/ExtViewAction";
export type { ExtViewBadge as ViewBadge } from "@tentacle-tv/core/generated/ExtViewBadge";
export type { ExtViewCalendarDay as ViewCalendarDay } from "@tentacle-tv/core/generated/ExtViewCalendarDay";
export type { ExtViewCalendarEvent as ViewCalendarEvent } from "@tentacle-tv/core/generated/ExtViewCalendarEvent";
export type { ExtViewClientContext as ViewClientContext } from "@tentacle-tv/core/generated/ExtViewClientContext";
export type { ExtViewDo as ViewDo } from "@tentacle-tv/core/generated/ExtViewDo";
export type { ExtViewDocument as ViewDocument } from "@tentacle-tv/core/generated/ExtViewDocument";
export type { ExtViewEmpty as ViewEmpty } from "@tentacle-tv/core/generated/ExtViewEmpty";
export type { ExtViewField as ViewField } from "@tentacle-tv/core/generated/ExtViewField";
export type { ExtViewGridItem as ViewGridItem } from "@tentacle-tv/core/generated/ExtViewGridItem";
export type { ExtViewImage as ViewImage } from "@tentacle-tv/core/generated/ExtViewImage";
export type { ExtViewJourney as ViewJourney } from "@tentacle-tv/core/generated/ExtViewJourney";
export type { ExtViewListItem as ViewListItem } from "@tentacle-tv/core/generated/ExtViewListItem";
export type { ExtViewLogo as ViewLogo } from "@tentacle-tv/core/generated/ExtViewLogo";
export type { ExtViewMore as ViewMore } from "@tentacle-tv/core/generated/ExtViewMore";
export type { ExtViewNode as ViewNode } from "@tentacle-tv/core/generated/ExtViewNode";
export type { ExtViewPage as ViewPage } from "@tentacle-tv/core/generated/ExtViewPage";
export type { ExtViewProgress as ViewProgress } from "@tentacle-tv/core/generated/ExtViewProgress";
export type { ExtViewSelect as ViewSelect } from "@tentacle-tv/core/generated/ExtViewSelect";
export type { ExtViewSlide as ViewSlide } from "@tentacle-tv/core/generated/ExtViewSlide";
export type { ExtViewTab as ViewTab } from "@tentacle-tv/core/generated/ExtViewTab";
export type { ExtViewTone as ViewTone } from "@tentacle-tv/core/generated/ExtViewTone";
export type { ExtViewValue as ViewValue } from "@tentacle-tv/core/generated/ExtViewValue";

import type { ExtViewNode } from "@tentacle-tv/core/generated/ExtViewNode";

export type NodeKind = ExtViewNode["kind"];
/** Un nœud d'une sorte donnée : `NodeOf<"list">`. */
export type NodeOf<K extends NodeKind> = Extract<ExtViewNode, { kind: K }>;

/** L'état d'une vue : onglet, filtres, période. Toujours du texte. */
export type ViewState = Record<string, string>;
/** Où est une vue : son extension, sa route, son état. */
export interface ViewAddress {
  pluginId: string;
  path: string;
  state: ViewState;
}
