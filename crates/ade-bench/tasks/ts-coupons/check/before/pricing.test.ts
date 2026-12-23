import assert from "node:assert/strict";
import { test } from "node:test";
import { Cart } from "../src/cart.ts";
import { shopCatalog } from "../src/catalog.ts";
import { priceCart } from "../src/pricing.ts";

const NOON = new Date("2026-03-14T11:00:00Z");

function cartOf(items: Record<string, number>): Cart {
  const cart = new Cart(shopCatalog);
  for (const [sku, quantity] of Object.entries(items)) {
    cart.add(sku, quantity);
  }
  return cart;
}

test("ten of a kind are ten percent cheaper, rounded per line", () => {
  const totals = priceCart(cartOf({ "TEA-MINT": 11, CANDLE: 9 }), { now: NOON });
  assert.equal(totals.lines[0].grossCents, 3685);
  assert.equal(totals.lines[0].bulkDiscountCents, 369);
  assert.equal(totals.lines[1].bulkDiscountCents, 0);
  assert.equal(totals.subtotalCents, 3316 + 2691);
});

test("standard shipping is free from fifty", () => {
  assert.equal(priceCart(cartOf({ CARD: 9 })).shippingCents, 490);
  assert.equal(priceCart(cartOf({ POT: 1 })).shippingCents, 0);
  assert.equal(priceCart(cartOf({ POT: 1 }), { shipping: "express" }).shippingCents, 1250);
});

test("the member discount does not take free shipping away", () => {
  const cart = cartOf({ "TEA-EARL": 4 });
  const member = { tier: "gold", lastDay: "2026-12-31" } as const;
  const totals = priceCart(cart, { member, now: NOON });
  assert.equal(totals.subtotalCents, 5100);
  assert.equal(totals.memberDiscountCents, 255);
  assert.equal(totals.shippingCents, 0);
  assert.equal(totals.totalCents, 4845);
});

test("a membership counts to the end of its last day in the shop", () => {
  const cart = cartOf({ CUP: 1 });
  const member = { tier: "silver", lastDay: "2026-03-14" } as const;
  const before = new Date("2026-03-14T22:59:00Z");
  const after = new Date("2026-03-14T23:00:00Z");
  assert.equal(priceCart(cart, { member, now: before }).memberPercent, 3);
  assert.equal(priceCart(cart, { member, now: after }).memberPercent, 0);
});

test("the VAT is part of the total", () => {
  const totals = priceCart(cartOf({ BLANKET: 1 }), { now: NOON });
  assert.equal(totals.totalCents, 7990);
  assert.equal(totals.vatCents, 1332);
});

test("an empty cart costs nothing", () => {
  const totals = priceCart(new Cart(shopCatalog), { shipping: "express" });
  assert.equal(totals.totalCents, 0);
  assert.equal(totals.vatCents, 0);
});
