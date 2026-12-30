/**
 * L'ENVOL d'une page (« Mue TV ») : l'image d'une carte devient celle de la page
 * qu'elle ouvre, puis y retourne. La géométrie seule. Module pur.
 */

/** Une place à l'écran, en points. */
export interface FlightBox {
  x: number;
  y: number;
  width: number;
  height: number;
}

/**
 * Comment poser l'image de la page (`art`) sur la place d'une carte (`box`) :
 * elle la COUVRE (`scale`, un seul agrandissement, rien n'est étiré), centrée
 * dessus, et ce qui dépasse est coupé. PUR.
 */
export interface FlightPose {
  scale: number;
  dx: number;
  dy: number;
  /** Ce qui est coupé de chaque côté, en points de l'image à sa taille. */
  cutX: number;
  cutY: number;
}

export function flightPose(box: FlightBox, art: FlightBox): FlightPose {
  const scale = Math.max(box.width / art.width, box.height / art.height);
  return {
    scale,
    dx: box.x + box.width / 2 - art.x - art.width / 2,
    dy: box.y + box.height / 2 - art.y - art.height / 2,
    cutX: (art.width - box.width / scale) / 2,
    cutY: (art.height - box.height / scale) / 2,
  };
}

/**
 * Où l'image d'une page RENTRE quand on la quitte : la carte d'où elle vient.
 * Une page qui en REMPLACE une autre (la suite de fiches, `nav/detailChain`)
 * garde la carte de celle-ci : la sienne est partie avec la page remplacée, et
 * Retour ramène avant la première fiche. `replaced` : la carte de la page
 * remplacée (nulle : elle n'en avait pas) ; absente : la page s'empile.
 */
export function flightHome(own: FlightBox | null, replaced?: FlightBox | null): FlightBox | null {
  return replaced === undefined ? own : replaced;
}

/** Le repère que lit la transition native au retour (`TentaclePageFlight.m`) : où rentrer. */
export const artMark = (flight: FlightBox): string =>
  `page:art:${[flight.x, flight.y, flight.width, flight.height].map((v) => Math.round(v)).join(",")}`;
