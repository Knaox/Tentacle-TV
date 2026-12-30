import { NotesRedesign, TransientNoticeRedesign } from "../redesignWiring/overlays/noticesRedesign";

/**
 * Ce qui informe sans prendre le focus, monté une fois au-dessus du navigateur,
 * donc aussi en pleine lecture : les messages que l'administrateur envoie à ce
 * téléviseur — depuis le tableau de bord de Jellyfin (`DisplayMessage`) ou celui
 * de Tentacle —, l'avis du jumelage expiré, et les avis brefs de l'app
 * (`showNotice`).
 *
 * La file (délais bornés, deux au plus, effacement toujours seul) :
 * `useSessionMessages` ; le rendu : la refonte (`noticesRedesign`).
 */
export function TVSessionMessageHost() {
  return (
    <>
      <NotesRedesign />
      <TransientNoticeRedesign />
    </>
  );
}
