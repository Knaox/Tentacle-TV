import React, { type ReactElement, type ReactNode } from "react";
import type { ProblemActionKey } from "@tentacle-tv/core/generated/ProblemActionKey";
import { crashProblem } from "@/problems/crash";
import { noteProblem } from "@/problems/problemJournal";
import { ProblemState } from "./ProblemState";

interface Props {
  children: ReactNode;
  /** L'écran (nom de la route) : il entre au journal, jamais ses paramètres. */
  screen?: string;
  /** Revenir à l'écran d'avant ; absent : seul « Réessayer » est offert. */
  onBack?: () => void;
}

interface State {
  crash: { error: unknown } | null;
}

/**
 * La limite d'erreur d'UN écran : un écran qui plante en se dessinant ne
 * devient jamais une page blanche ni un arrêt de l'app. Il cède la place au
 * message commun (« Cet écran n'a pas pu s'afficher », la pieuvre, Réessayer,
 * Retour) ; les autres écrans de la pile et la barre d'onglets continuent.
 * Le message brut et la pile restent hors de l'écran : seul le message,
 * repliable sous « Détails », et le code du support. Posée sur chaque écran
 * par `screenLayout` (`withScreenBoundary`).
 */
export class ScreenErrorBoundary extends React.Component<Props, State> {
  state: State = { crash: null };

  static getDerivedStateFromError(error: unknown): State {
    return { crash: { error } };
  }

  componentDidCatch(error: unknown): void {
    noteProblem(crashProblem(error), { screen: this.props.screen });
    if (__DEV__) console.error("[ScreenErrorBoundary]", this.props.screen, error);
  }

  private handleAction = (key: ProblemActionKey) => {
    if (key === "back" && this.props.onBack) {
      this.props.onBack();
      return;
    }
    this.setState({ crash: null });
  };

  render() {
    const { crash } = this.state;
    if (!crash) return this.props.children;
    return <ProblemState model={crashProblem(crash.error, !!this.props.onBack)} onAction={this.handleAction} />;
  }
}

interface LayoutArgs {
  route: { name: string; key: string };
  navigation: { canGoBack(): boolean; goBack(): void };
  children: ReactElement;
}

/**
 * Le `screenLayout` d'un navigateur (pile, onglets) : chaque écran dans sa
 * propre limite d'erreur. La clé de route la remet à zéro pour un nouvel écran.
 */
export function withScreenBoundary({ route, navigation, children }: LayoutArgs): ReactElement {
  return (
    <ScreenErrorBoundary
      key={route.key}
      screen={route.name}
      onBack={navigation.canGoBack() ? () => navigation.goBack() : undefined}
    >
      {children}
    </ScreenErrorBoundary>
  );
}
