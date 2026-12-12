import { expect, test } from "vitest";

import { outliers } from "./outliers";

test("fewer than 5 costed turns flag nothing; nulls are skipped (9.12)", () => {
  expect(outliers([0.1, 0.1, 0.1, 9])).toEqual(new Set());
  expect(outliers([0.1, null, 0.1, null, 0.1, 9])).toEqual(new Set());
});

test("a turn at least 3 times the median and at least $0.25 is flagged (9.12)", () => {
  // median 0.2: 0.61 is over 3x, 0.59 is not
  expect(outliers([0.2, 0.2, 0.2, 0.61, 0.59, 0.2, null])).toEqual(
    new Set([3]),
  );
  // the factor is a parameter
  expect(outliers([0.2, 0.2, 0.2, 0.61, 0.59, 0.2], 2.5)).toEqual(
    new Set([3, 4]),
  );
});

test("cheap sessions never flag: the dollar floor (9.12)", () => {
  expect(outliers([0.01, 0.01, 0.01, 0.01, 0.2])).toEqual(new Set());
  expect(outliers([0.01, 0.01, 0.01, 0.01, 0.2], 3, 0.1)).toEqual(new Set([4]));
});
