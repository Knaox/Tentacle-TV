import { memo } from "react";
import { StyleSheet } from "react-native";
import { Chip } from "../../controls/Chip";
import { FocusGroup } from "../../focus/FocusGroup";
import { FocusSection, type FocusSectionReveal } from "../../focus/FocusSection";
import { useSectionFocus } from "../../openRow/pageSections";
import type { FilterPillModel, LibraryFilterKey } from "./libraryTypes";

/**
 * Les pastilles d'une bibliothèque (artefact « Mue TV », `tools`) : « Ranger
 * par », « Filtrer », « Trier », « Au hasard », sur une ligne. Tous les filtres
 * sont dans le volet « Filtrer » ; une page qui en porte le dit sur cette
 * pastille — son voile et ce qu'elle retient —, pas par une rangée de plus.
 *
 * Clés de focus : `pill:<nom>`. Clé de groupe : `filters`, sur toute la largeur
 * de la page : de n'importe quelle affiche, HAUT y trouve une cible. La ligne
 * est une SECTION (`filters:pills`) : BAS mène à la rangée au plus proche ; y
 * revenir remonte la page en haut.
 */
const BAR_REVEAL: FocusSectionReveal = { mode: "start" };
/** Au-dessus de la première rangée : rien n'est passé (`openRow/pageSections`). */
export const HEADER_RANK = -1;

export interface FilterBarProps {
  pills: FilterPillModel[];
  onPressPill?: (key: LibraryFilterKey) => void;
}

export const FilterBar = memo(function FilterBar({ pills, onPressPill }: FilterBarProps) {
  // Le focus sur une pastille ferme la carte ouverte dessous et rend la page à son début.
  const onSectionFocus = useSectionFocus(HEADER_RANK);
  return (
    <FocusGroup focusKey="filters">
      <FocusSection focusKey="filters:pills" reveal={BAR_REVEAL} style={styles.pills}>
        {pills.map((pill) => (
          <Chip
            key={pill.key}
            icon={pill.icon}
            label={pill.label}
            detail={pill.value}
            selected={pill.active}
            focusKey={`pill:${pill.key}`}
            accessibilityLabel={pill.value ? `${pill.label}, ${pill.value}` : pill.label}
            onPress={onPressPill ? () => onPressPill(pill.key) : undefined}
            onFocusChange={(focused) => { if (focused) onSectionFocus(`pill:${pill.key}`); }}
          />
        ))}
      </FocusSection>
    </FocusGroup>
  );
});

const styles = StyleSheet.create({
  pills: { flexDirection: "row", gap: 16 },
});
