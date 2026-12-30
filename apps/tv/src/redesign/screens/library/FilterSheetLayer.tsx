import { memo } from "react";
import { FadingModal } from "../../motion/FadingModal";
import { ChoiceSheet } from "./ChoiceSheet";
import { FilterMenu } from "./FilterMenu";
import type { FilterSheetHandlers, FilterSheetStack } from "./libraryTypes";

/**
 * Les volets d'une bibliothèque ou d'une liste : dans une `Modal` (son propre
 * contrôleur de vue, où le focus reste, que Menu ou Retour referme :
 * `onSheetClose`). Le volet « Filtrer » reste dessous quand la liste d'un
 * critère s'ouvre ; elle refermée, on l'y retrouve tel quel.
 *
 * L'ensemble s'efface d'un seul fondu avant que la Modal ne se retire
 * (`FadingModal`, puis `onSheetExited`). Pendant ce fondu, plus aucun geste ne
 * passe.
 */
export interface FilterSheetLayerProps extends FilterSheetHandlers {
  sheet?: FilterSheetStack | null;
  onSheetClose?: () => void;
  onSheetExited?: () => void;
}

const noop = () => {};

export const FilterSheetLayer = memo(function FilterSheetLayer(props: FilterSheetLayerProps) {
  return (
    <FadingModal value={props.sheet ?? null} onRequestClose={props.onSheetClose ?? noop} onExited={props.onSheetExited}>
      {({ menu, choice }, leaving) => (
        <>
          {menu ? (
            <FilterMenu
              menu={menu}
              covered={choice !== null}
              onSheetRow={leaving ? undefined : props.onSheetRow}
              onSheetClear={leaving ? undefined : props.onSheetClear}
              onSheetApply={leaving ? undefined : props.onSheetApply}
            />
          ) : null}
          {choice ? <ChoiceSheet key={choice.filter} sheet={choice} onSheetOption={leaving ? undefined : props.onSheetOption} /> : null}
        </>
      )}
    </FadingModal>
  );
});
