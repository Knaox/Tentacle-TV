/** Une feuille dont le contenu agit dans la vue qui l'ouvre. La coquille la dessine ailleurs : sans cela, elle perd la vue. */
import type { ComponentProps } from "react";
import { Sheet } from "@/kit/shell";
import { useViewScope, ViewScopeProvider } from "../act/ViewScope";

export function ScopedSheet({ children, ...sheet }: ComponentProps<typeof Sheet>) {
  const scope = useViewScope();
  return <Sheet {...sheet}><ViewScopeProvider value={scope}>{children}</ViewScopeProvider></Sheet>;
}
