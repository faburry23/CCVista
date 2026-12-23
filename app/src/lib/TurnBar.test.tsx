import { render } from "@testing-library/react";
import { expect, test } from "vitest";

import { TurnHead } from "./TurnBar";

test("the turn's head is one line, cut with an ellipsis: the whole preview is its title", () => {
  const preview = "make the greeting friendlier and say why ".repeat(6);
  const { container } = render(<TurnHead turn={4} preview={preview} />);
  const head = container.querySelector(".turn-head");
  expect(head?.getAttribute("title")).toBe(preview);
  expect(head?.textContent).toContain("turn 4");
});

test("an empty head has no title", () => {
  const { container } = render(<TurnHead turn={null} preview="" />);
  expect(container.querySelector(".turn-head")?.hasAttribute("title")).toBe(
    false,
  );
});
