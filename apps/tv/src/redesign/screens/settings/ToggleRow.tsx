import { memo } from "react";
import type { IconName } from "../../icons/Icon";
import { ListRow } from "../../list/ListRow";

/**
 * Un réglage oui/non : LA ligne (`list/ListRow`), OK bascule. Le titre dit ce
 * qu'on règle, la phrase dessous ce que ça change, et à droite l'état en
 * toutes lettres — « Activé », à la couleur vive : à 3 m, la position d'un
 * pouce ne suffit pas à dire où on en est.
 */
export interface ToggleRowProps {
  icon?: IconName;
  title: string;
  description?: string;
  value: boolean;
  onLabel: string;
  offLabel: string;
  focusKey: string;
  onToggle?: (next: boolean) => void;
}

export const ToggleRow = memo(function ToggleRow({ icon, title, description, value, onLabel, offLabel, focusKey, onToggle }: ToggleRowProps) {
  const state = value ? onLabel : offLabel;
  return (
    <ListRow
      focusKey={focusKey}
      icon={icon}
      title={title}
      note={description}
      value={state}
      valueActive={value}
      accessibilityLabel={`${title} : ${state}`}
      onPress={onToggle ? () => onToggle(!value) : undefined}
    />
  );
});
