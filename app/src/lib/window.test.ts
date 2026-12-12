import { expect, test } from "vitest";

import { scoped, windowLabel } from "./window";

const at = (href: string) => ({ href }) as Location;

test("the window's label comes from the address; main when it has none (note 10)", () => {
  expect(windowLabel(at("http://127.0.0.1:5/?token=t&follow=any&app=1"))).toBe(
    "main",
  );
  expect(windowLabel(at("http://127.0.0.1:5/?follow=any&window=w2"))).toBe(
    "w2",
  );
});

test("main keeps the plain key; another window suffixes its label", () => {
  expect(scoped("follow.pin", at("http://127.0.0.1:5/"))).toBe("follow.pin");
  expect(scoped("last", at("http://127.0.0.1:5/?window=w3"))).toBe("last:w3");
});
