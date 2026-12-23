import assert from "node:assert/strict";
import { test } from "node:test";
import { openShop } from "./helpers.ts";

const PAGES = [
  "/tools",
  "/calendar/saw-3?month=2026-05",
  "/calendar/mixer-1?month=2026-05",
  "/rentals",
  "/rentals/r-101",
  "/rentals/r-101/invoice",
  "/overdue",
  "/reminders",
];

function read(shop: ReturnType<typeof openShop>): string[] {
  return PAGES.map((page) => JSON.stringify(shop.handle("GET", page)));
}

test("reading pages again gives the same answers", () => {
  const shop = openShop();
  const first = read(shop);
  assert.deepEqual(read(shop), first);
  assert.deepEqual(read(shop), first);
  assert.deepEqual(
    PAGES.map((page) => JSON.stringify(openShop().handle("GET", page))),
    first,
  );
});

test("a refused extension changes nothing", () => {
  const shop = openShop();
  const before = read(shop);
  assert.equal(shop.handle("POST", "/rentals/r-102/extend", { days: 2 }).status, 409);
  assert.deepEqual(read(shop), before);
});
