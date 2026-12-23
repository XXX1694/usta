import assert from "node:assert/strict";
import { test } from "node:test";
import { openShop } from "./helpers.ts";

test("a free tool can be booked", () => {
  const shop = openShop();
  const answer = shop.handle("POST", "/rentals", {
    tool: "ladder-2",
    customer: " Rosa Lind ",
    from: "2026-05-18",
    to: "2026-05-19",
  });
  assert.equal(answer.status, 201);
  assert.deepEqual(answer.body, {
    id: "r-109",
    tool: "ladder-2",
    customer: "Rosa Lind",
    from: "2026-05-18",
    to: "2026-05-19",
    returnedOn: null,
    extras: [],
  });
});

test("a booking next to another one is fine, on the same day it is not", () => {
  const shop = openShop();
  const book = (from: string, to: string) =>
    shop.handle("POST", "/rentals", { tool: "saw-3", customer: "Rosa Lind", from, to });
  assert.deepEqual(book("2026-05-13", "2026-05-14"), {
    status: 409,
    body: { error: "saw-3 is taken on 2026-05-14" },
  });
  assert.equal(book("2026-05-13", "2026-05-13").status, 201);
});

test("a tool that came back early is free earlier", () => {
  const answer = openShop().handle("POST", "/rentals", {
    tool: "saw-3",
    customer: "Rosa Lind",
    from: "2026-05-06",
    to: "2026-05-07",
  });
  assert.equal(answer.status, 201);
});

test("a rental can be extended while the tool is free", () => {
  const shop = openShop();
  assert.equal(shop.handle("POST", "/rentals/r-102/extend", { days: 1 }).status, 200);
  const rental = shop.handle("GET", "/rentals/r-102").body as { to: string };
  assert.equal(rental.to, "2026-05-13");
});

test("an extension into the next rental is refused", () => {
  assert.deepEqual(openShop().handle("POST", "/rentals/r-102/extend", { days: 3 }), {
    status: 409,
    body: { error: "saw-3 is taken on 2026-05-14" },
  });
});

test("nonsense is answered with 400 and unknown ids with 404", () => {
  const shop = openShop();
  assert.equal(shop.handle("POST", "/rentals", { tool: "saw-3" }).status, 400);
  assert.equal(shop.handle("POST", "/rentals/r-102/extend", { days: 0 }).status, 400);
  assert.equal(shop.handle("POST", "/rentals/r-102/return", { on: "2026-02-30" }).status, 400);
  assert.equal(shop.handle("GET", "/rentals/r-999").status, 404);
  assert.equal(shop.handle("GET", "/calendar/saw-9?month=2026-05").status, 404);
  assert.equal(shop.handle("GET", "/cellar").status, 404);
});
