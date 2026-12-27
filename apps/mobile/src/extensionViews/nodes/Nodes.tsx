/**
 * LES NŒUDS d'une vue : la liste fermée du contrat, chacun dessiné avec les pièces de l'app. Rien n'est décidé ici : la vue
 * dit, l'app dessine, un geste repart par `act`. Un nœud garde sa PLACE (`at`) d'une relecture à l'autre, et ce qu'on y a
 * déplié ou choisi avec elle ; inchangé, il ne se redessine pas.
 */
import { memo, useMemo } from "react";
import { StyleSheet, View } from "react-native";
import { Divider, useKitSize } from "@/kit";
import { CalendarNode } from "../calendar/CalendarNode";
import { FormNode } from "../fields/FormNode";
import type { NodeOf, ViewNode } from "../types";
import { ActionButtons } from "./ActionButton";
import { CodeNode, EmptyBlock, FactsNode, ImageNode, NoticeNode, ProgressNode, StatsNode, TextNode } from "./blocks";
import { GridNode, ListNode } from "./Collections";
import { HeaderCard } from "./HeaderCard";
import { planNodes, type Block } from "./plan";
import { RatingNode } from "./RatingNode";
import { SectionNode } from "./SectionNode";
import { StepsNode } from "./StepsNode";
import { TableNode } from "./TableNode";
import { ActionTiles } from "./tiles";
import { ToolRun } from "./ToolRun";

interface NodesProps {
  nodes: readonly ViewNode[];
  at: string;
  /** Dans un élément déplié, une étape : tout se serre. */
  dense?: boolean;
}

export const Nodes = memo(function Nodes({ nodes, at, dense }: NodesProps) {
  const blocks = useMemo(() => planNodes(nodes, at), [nodes, at]);
  return <Blocks blocks={blocks} dense={dense} />;
});

/** Une section garde ses distances d'elle-même ; un autre bloc est à seize points du précédent. */
export const Blocks = memo(function Blocks({ blocks, dense }: { blocks: readonly Block[]; dense?: boolean }) {
  return (
    <>
      {blocks.map((block, rank) => (
        <View key={block.at} style={rank === 0 ? st.first : isSection(block) ? null : dense ? st.tight : st.gap}>
          {block.kind === "tools" ? <ToolRun tools={block.tools} /> : <Node node={block.node} at={block.at} first={rank === 0} />}
        </View>
      ))}
    </>
  );
});

const isSection = (block: Block) => block.kind === "node" && (block.node.kind === "section" || block.node.kind === "columns");

const Node = memo(function Node({ node, at, first }: { node: ViewNode; at: string; first: boolean }) {
  switch (node.kind) {
    case "text": return <TextNode node={node} />;
    case "section": return <SectionNode node={node} at={at} first={first} />;
    case "columns": return <ColumnsNode node={node} at={at} />;
    // En tête de page, c'est une scène (`pages/ViewScene`) ; plus bas, une carte.
    case "header": return <HeaderCard node={node} at={at} />;
    case "carousel": return <SlideRail node={node} at={at} />;
    case "list": return <ListNode node={node} at={at} />;
    case "grid": return <GridNode node={node} at={at} />;
    case "calendar": return <CalendarNode node={node} at={at} />;
    case "rating": return <RatingNode node={node} at={at} />;
    case "form": return <FormNode node={node} at={at} />;
    case "table": return <TableNode node={node} at={at} />;
    case "notice": return <NoticeNode node={node} at={at} />;
    case "stats": return <StatsNode node={node} />;
    case "facts": return <FactsNode node={node} />;
    case "progress": return <ProgressNode node={node} />;
    case "steps": return <StepsNode node={node} at={at} />;
    case "code": return <CodeNode node={node} />;
    case "image": return <ImageNode node={node} />;
    case "actions": return node.style === "tiles" ? <ActionTiles items={node.items} at={at} /> : <ActionButtons actions={node.items} at={at} lead />;
    case "empty": return <EmptyBlock empty={node.empty} at={at} />;
    case "divider": return <Divider />;
    case "tabs": case "filters": return <ToolRun tools={[node]} />;
    // Une sorte venue après cette app : elle ne se montre pas, le reste de la vue si.
    default: return null;
  }
});

/** Un carrousel ailleurs qu'en tête de page : ses diapositives en rangée, chacune une carte couchée. */
function SlideRail({ node, at }: { node: NodeOf<"carousel">; at: string }) {
  const grid = useMemo<NodeOf<"grid">>(() => ({
    kind: "grid", layout: "landscape", row: true, total: null, empty: null, more: null, select: null, seeAll: null,
    items: node.slides.map((slide) => ({
      id: slide.id, title: slide.title, subtitle: slide.subtitle, image: slide.backdrop ?? slide.poster, backdrop: slide.backdrop, badges: slide.badges, band: null,
      lines: [], logos: [], progress: null, rating: null, subject: slide.subject, open: slide.open, primary: null, actions: slide.actions,
    })),
  }), [node]);
  return <GridNode node={grid} at={at} />;
}

/** Des colonnes : côte à côte quand la largeur le permet, l'une sous l'autre au téléphone. */
function ColumnsNode({ node: { children, aside }, at }: { node: NodeOf<"columns">; at: string }) {
  const { wide, pad } = useKitSize();
  const beside = wide || (pad && children.length <= 2);
  if (!beside) return <>{children.map((child, rank) => <Nodes key={rank} nodes={[child]} at={`${at}.${rank}`} />)}</>;
  return (
    <View style={st.columns}>
      {children.map((child, rank) => (
        <View key={rank} style={{ flex: aside && rank === children.length - 1 ? 1 : aside ? 1.7 : 1, minWidth: 0 }}><Nodes nodes={[child]} at={`${at}.${rank}`} /></View>
      ))}
    </View>
  );
}

const st = StyleSheet.create({
  first: { marginTop: 0 },
  gap: { marginTop: 16 },
  tight: { marginTop: 10 },
  columns: { flexDirection: "row", gap: 36 },
});
