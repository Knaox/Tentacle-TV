import type { NativeStackScreenProps } from "@react-navigation/native-stack";
import type { RootStackParamList } from "../navigation/types";
import { BrowseRedesign } from "../redesignWiring/browse/BrowseRedesign";
import { PersonRedesign } from "../redesignWiring/browse/PersonRedesign";

type Props = NativeStackScreenProps<RootStackParamList, "SearchBrowse">;

/**
 * La recherche approfondie : les titres d'une personne, un genre ou un studio,
 * dans la bibliothèque (`/api/search/person|genre|studio`) — la refonte,
 * `redesignWiring/browse`. Rien de ce qui n'est pas sur le serveur :
 * c'est une étagère, pas un catalogue.
 */
export function SearchBrowseScreen(props: Props) {
  const { kind, id, name } = props.route.params;
  return kind === "person" ? <PersonRedesign id={id} name={name} /> : <BrowseRedesign kind={kind} name={name} />;
}
