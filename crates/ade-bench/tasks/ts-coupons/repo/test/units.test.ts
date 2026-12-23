import assert from "node:assert/strict";
import { test } from "node:test";
import { Catalog, shopCatalog } from "../src/catalog.ts";
import { shopDay } from "../src/days.ts";
import { formatCents, percentOf } from "../src/money.ts";

test("cents are printed with two digits", () => {
  assert.equal(formatCents(5), "0.05");
  assert.equal(formatCents(123456), "1234.56");
  assert.equal(formatCents(-190), "-1.90");
});

test("half a cent is rounded up", () => {
  assert.equal(percentOf(335, 10), 34);
  assert.equal(percentOf(334, 10), 33);
});

test("the day of the shop is the day in Vienna", () => {
  assert.equal(shopDay(new Date("2026-01-31T22:59:00Z")), "2026-01-31");
  assert.equal(shopDay(new Date("2026-01-31T23:00:00Z")), "2026-02-01");
  assert.equal(shopDay(new Date("2026-07-31T22:00:00Z")), "2026-08-01");
});

test("a catalog refuses the same sku twice", () => {
  const card = shopCatalog.find("CARD");
  assert.throws(() => new Catalog([card, card]), /duplicate sku/);
  assert.equal(shopCatalog.inCategory("tea").length, 3);
});
