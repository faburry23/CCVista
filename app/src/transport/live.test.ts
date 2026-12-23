import { expect, test } from "vitest";

import { liveSubscribe, openingSubscribe, takeSession } from "./live";

test("a browser tab follows the server's folder; the desktop window the newest session", () => {
  const at = (href: string) => ({ href }) as Location;
  expect(liveSubscribe(null, at("http://127.0.0.1:5/"))).toEqual({
    type: "subscribe",
    sub: "main",
    project: null,
    history: "all",
  });
  expect(
    liveSubscribe(null, at("http://127.0.0.1:5/?follow=any")),
  ).toMatchObject({
    any: true,
  });
});

test("a locked window goes back to its session, wherever it follows (FLW-4d)", () => {
  const at = (href: string) => ({ href }) as Location;
  for (const href of ["http://127.0.0.1:5/", "http://127.0.0.1:5/?follow=any"])
    expect(liveSubscribe("s1", at(href))).toEqual({
      type: "subscribe",
      sub: "main",
      project: null,
      session: "s1",
      history: "all",
    });
});

test("a browser tab still subscribes its project at open; the app's window waits (note 30)", () => {
  const at = (href: string) => ({ href }) as Location;
  expect(openingSubscribe(at("http://127.0.0.1:5/"))).toEqual({
    type: "subscribe",
    sub: "main",
    project: null,
    history: "all",
  });
  expect(openingSubscribe(at("http://127.0.0.1:5/?follow=any&app=1"))).toBe(
    null,
  );
});

test("takeSession reads the window's first session and takes it out of the address (note 10)", () => {
  window.history.replaceState(null, "", "/?follow=any&window=w2&session=s9");
  try {
    expect(takeSession()).toBe("s9");
    expect(window.location.search).toBe("?follow=any&window=w2");
    expect(takeSession()).toBeNull();
  } finally {
    window.history.replaceState(null, "", "/");
  }
});
