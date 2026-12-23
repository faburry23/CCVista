// A fake board on the other end of the channel.
import type { Channel } from "../src/index";

export function fakeBoard() {
  const sent: Record<string, unknown>[] = [];
  // every listener hears every message, as every `message` listener of a page does
  const handlers = new Set<(m: unknown) => void>();
  const channel: Channel = {
    post: (m) => void sent.push(m),
    listen: (h) => {
      handlers.add(h);
      return () => void handlers.delete(h);
    },
  };
  const say = (m: Record<string, unknown>) =>
    handlers.forEach((h) => h({ ccboard: 1, ...m }));
  const init = (extra: Record<string, unknown> = {}) =>
    say({
      type: "init",
      pane: "letter-count",
      props: {
        mode: "full",
        size: { w: 600, h: 400 },
        visible: true,
        focused: false,
        zoomed: false,
        selection: null,
        filter: "",
        atLatest: true,
      },
      slices: { turns: { entries: [{ turn: 1 }] } },
      events: [],
      status: { state: "working", doing: "" },
      session: { id: "s1" },
      ...extra,
    });
  return { channel, sent, say, init };
}

export const tick = () => new Promise((r) => setTimeout(r, 0));
