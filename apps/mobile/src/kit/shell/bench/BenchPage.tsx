import { useState } from "react";
import { View } from "react-native";
import { Caption, GiantTitle, Gutter, OrderRow, Row, SwipeRow } from "../..";
import { useDragOrder, useDragOrderRow, useSwipeRow, type DragOrder } from "../../motion";
import { ScreenScroll } from "../../navigation";
import { toast } from "../toastStore";

const START = ["Spring", "Tears of Steel", "Cosmos Laundromat", "Charge", "Sprite Fright", "Sintel"];
const ROW = 62;

/** Les lignes : celles qu'on glisse, et celles qu'on range. */
export function BenchPage() {
  const [rows, setRows] = useState(START);
  const [order, setOrder] = useState(START.slice(0, 5));
  const move = (from: number, to: number) => setOrder((now) => {
    const next = [...now];
    next.splice(to, 0, ...next.splice(from, 1));
    return next;
  });
  const drag = useDragOrder({ count: order.length, rowHeight: ROW, onMove: move });
  return (
    <ScreenScroll belowHeader>
      <Gutter>
        <GiantTitle size="page">Des lignes</GiantTitle>
        <Caption>Glisser</Caption>
        {rows.map((name) => (
          <SwipeLine key={name} name={name} onRemove={() => { setRows((now) => now.filter((x) => x !== name)); toast({ text: `${name} retiré`, icon: "trash-regular" }); }} />
        ))}
        <Caption>Ranger</Caption>
        <View>{order.map((name, i) => <OrderLine key={name} order={drag} index={i} name={name} />)}</View>
      </Gutter>
    </ScreenScroll>
  );
}

function SwipeLine({ name, onRemove }: { name: string; onRemove: () => void }) {
  const swipe = useSwipeRow({ onLeft: onRemove, removesLeft: true, onRight: () => toast({ text: `Reprendre ${name}`, icon: "play-fill" }) });
  return <SwipeRow swipe={swipe}><Row title={name} note="Glissez" /></SwipeRow>;
}

function OrderLine({ order, index, name }: { order: DragOrder; index: number; name: string }) {
  const drag = useDragOrderRow(order, index);
  return (
    <OrderRow drag={drag} lifted={order.lifted === index} handleLabel={`Déplacer ${name}`}>
      <View style={{ height: ROW, justifyContent: "center" }}><Row title={name} /></View>
    </OrderRow>
  );
}
