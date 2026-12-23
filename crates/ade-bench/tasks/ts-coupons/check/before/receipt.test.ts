import assert from "node:assert/strict";
import { test } from "node:test";
import { Cart } from "../src/cart.ts";
import { shopCatalog } from "../src/catalog.ts";
import { priceCart } from "../src/pricing.ts";
import { renderReceipt } from "../src/receipt.ts";

const NOON = new Date("2026-03-14T11:00:00Z");

test("a receipt lists lines, discounts, shipping and VAT", () => {
  const cart = new Cart(shopCatalog);
  cart.add("TEA-GREEN", 2);
  cart.add("CANDLE", 10);
  const member = { tier: "gold", lastDay: "2026-12-31" } as const;
  const receipt = renderReceipt(priceCart(cart, { member, now: NOON }), NOON);
  assert.equal(
    receipt,
    [
      "KORB & KERN",
      "2026-03-14",
      "----------------------------------------",
      "2 x Green tea 100 g                 9.80",
      "10 x Beeswax candle                29.90",
      "  bulk discount 10%                -2.99",
      "----------------------------------------",
      "Subtotal                           36.71",
      "Member discount 5%                 -1.84",
      "Shipping (standard)                 4.90",
      "----------------------------------------",
      "Total                              39.77",
      "incl. 20% VAT                       6.63",
    ].join("\n"),
  );
});

test("a receipt without a member has no member line", () => {
  const cart = new Cart(shopCatalog);
  cart.add("POT");
  const receipt = renderReceipt(priceCart(cart, { now: NOON }), NOON);
  assert.doesNotMatch(receipt, /Member/);
  assert.match(receipt, /^Shipping \(standard\) +0\.00$/m);
});
