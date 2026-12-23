import assert from "node:assert/strict";
import { test } from "node:test";
import { Cart } from "../src/cart.ts";
import { shopCatalog } from "../src/catalog.ts";
import type { Coupon } from "../src/coupons.ts";
import { priceCart } from "../src/pricing.ts";
import { renderReceipt } from "../src/receipt.ts";

const NOON = new Date("2026-03-14T11:00:00Z");
const MARCH = { firstDay: "2026-03-01", lastDay: "2026-03-31" };
const GOLD = { tier: "gold", lastDay: "2026-12-31" } as const;

const COUPONS: Coupon[] = [
  { code: "THANKS5", kind: "amount", value: 500, stacks: true, ...MARCH },
  { code: "TEA15", kind: "percent", value: 15, category: "tea", stacks: true, ...MARCH },
  { code: "FREESHIP", kind: "shipping", value: 0, ...MARCH },
  { code: "BIG20", kind: "percent", value: 20, minimumCents: 10000, stacks: true, ...MARCH },
  { code: "Solo30", kind: "percent", value: 30, ...MARCH },
];

function cartOf(items: Record<string, number>, codes: string[] = []): Cart {
  const cart = new Cart(shopCatalog, COUPONS);
  for (const [sku, quantity] of Object.entries(items)) {
    cart.add(sku, quantity);
  }
  for (const code of codes) {
    assert.equal(cart.applyCoupon(code, NOON).ok, true);
  }
  return cart;
}

function reasonFor(cart: Cart, code: string, now = NOON): string | undefined {
  const result = cart.applyCoupon(code, now);
  return result.ok ? undefined : result.reason;
}

test("the receipt of the document", () => {
  const cart = cartOf({ "TEA-GREEN": 2, CANDLE: 10, BLANKET: 1 }, [
    "thanks5",
    " tea15 ",
    "FreeShip",
    "BIG20",
  ]);
  cart.remove("BLANKET");
  const receipt = renderReceipt(priceCart(cart, { member: GOLD, now: NOON }), NOON);
  assert.equal(
    receipt.split("\n").slice(7).join("\n"),
    [
      "Subtotal                           36.71",
      "Coupon TEA15 15% on tea            -1.47",
      "Coupon THANKS5                     -5.00",
      "Member discount 5%                 -1.51",
      "Shipping (standard)                 4.90",
      "Coupon FREESHIP                    -4.90",
      "----------------------------------------",
      "Total                              28.73",
      "incl. 20% VAT                       4.79",
      "You saved                          15.87",
      "Not used: BIG20, needs 100.00",
    ].join("\n"),
  );
});

test("a coupon is refused for the first reason that is true", () => {
  const cart = cartOf({ CUP: 1 });
  assert.equal(reasonFor(cart, "NOPE"), "unknown");
  assert.equal(reasonFor(cart, "TEA15", new Date("2026-02-28T22:59:00Z")), "not-started");
  assert.equal(reasonFor(cart, "TEA15", new Date("2026-03-31T22:00:00Z")), "expired");
  assert.equal(reasonFor(cart, "TEA15"), "no-match");
  assert.equal(reasonFor(cart, "BIG20"), "minimum");
  assert.equal(reasonFor(cart, "SOLO30", new Date("2026-03-31T21:59:00Z")), undefined);
  assert.equal(reasonFor(cart, "solo30"), "already-applied");
  assert.equal(reasonFor(cart, "THANKS5"), "not-stackable");
  assert.equal(reasonFor(cart, "FREESHIP"), undefined);
  assert.deepEqual(cart.coupons(), ["Solo30", "FREESHIP"]);
});

test("a coupon that does not stack replaces the member discount while it is active", () => {
  const cart = cartOf({ CUP: 1 }, ["SOLO30"]);
  const during = priceCart(cart, { member: GOLD, now: NOON });
  assert.equal(during.memberPercent, 0);
  assert.equal(during.totalCents, 1190 - 357 + 490);
  const after = priceCart(cart, { member: GOLD, now: new Date("2026-04-02T10:00:00Z") });
  assert.equal(after.memberPercent, 5);
  assert.equal(after.unusedCoupons[0].reason, "expired");
});

test("coupons can cost free shipping, the member discount cannot", () => {
  const totals = priceCart(cartOf({ POT: 1 }, ["THANKS5"]), { now: NOON });
  assert.equal(totals.shippingCents, 490);
  const member = priceCart(cartOf({ POT: 1 }), { member: GOLD, now: NOON });
  assert.equal(member.shippingCents, 0);
});

test("a coupon takes only what is left", () => {
  const totals = priceCart(cartOf({ CARD: 1 }, ["THANKS5"]), { now: NOON });
  assert.equal(totals.coupons[0].amountCents, 250);
  assert.equal(totals.totalCents, 490);
});

test("a shipping coupon takes the standard price off express", () => {
  const cart = cartOf({ POT: 1 }, ["FREESHIP"]);
  assert.equal(priceCart(cart, { shipping: "express", now: NOON }).totalCents, 5450 + 760);
  assert.equal(priceCart(cart, { now: NOON }).coupons[0].amountCents, 0);
});

test("coupons are part of the snapshot", () => {
  const cart = cartOf({ CUP: 2 }, ["FREESHIP", "THANKS5"]);
  const stored = JSON.parse(JSON.stringify(cart.snapshot()));
  assert.deepEqual(stored.coupons, ["FREESHIP", "THANKS5"]);
  const restored = Cart.restore(shopCatalog, stored, COUPONS.slice(1));
  assert.deepEqual(restored.coupons(), ["FREESHIP"]);
  assert.equal(cart.removeCoupon(" freeship "), true);
  assert.equal(cart.removeCoupon("freeship"), false);
  cart.clear();
  assert.equal("coupons" in cart.snapshot(), false);
});
