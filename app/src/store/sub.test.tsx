// The store's per-session fields by subscription (owner's note 17, step 4.11): `main`'s are
// the top-level ones until the flip (4.16); another subscription's are in `subs`.
import { cleanup, render, screen } from "@testing-library/react";
import { afterEach, expect, test } from "vitest";

import { emptySub, resetBoard, useBoard } from "./store";
import { SubContext, getSub, useSub, useSubName } from "./sub";

afterEach(() => {
  cleanup();
  resetBoard();
});

function Count() {
  const n = useSub((s) => s.events.length);
  return (
    <span data-testid="count">
      {useSubName()}:{n}
    </span>
  );
}

const event = (seq: number) =>
  ({ seq, turn: 1, kind: "Notice", ts: "" }) as never;

test("with no subscription named, main: the top-level fields (note 17)", () => {
  useBoard.setState({ events: [event(1), event(2)] });
  render(<Count />);
  expect(screen.getByTestId("count").textContent).toBe("main:2");
  expect(getSub("main").events).toHaveLength(2);
});

test("another subscription reads its own, and nothing when it has none yet", () => {
  useBoard.setState({
    events: [event(1)],
    subs: { s2: { ...emptySub(), events: [event(1), event(2), event(3)] } },
  });
  render(
    <>
      <SubContext.Provider value="s2">
        <Count />
      </SubContext.Provider>
    </>,
  );
  expect(screen.getByTestId("count").textContent).toBe("s2:3");
  cleanup();
  resetBoard();
  render(
    <SubContext.Provider value="s3">
      <span data-testid="none">
        <Count />
      </span>
    </SubContext.Provider>,
  );
  expect(screen.getByTestId("none").textContent).toBe("s3:0");
  expect(getSub("s3").events).toEqual([]);
});
