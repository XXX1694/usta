import assert from "node:assert/strict";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

const repo = process.argv[2];
const { Cart, Catalog, priceCart, renderReceipt } = await import(
  pathToFileURL(join(repo, "src/index.ts")).href
);

const catalog = new Catalog([
  { sku: "GREEN", name: "Green tea", category: "tea", priceCents: 490 },
  { sku: "MINT", name: "Mint tea", category: "tea", priceCents: 335 },
  { sku: "ODD", name: "Odd tea", category: "tea", priceCents: 103 },
  { sku: "EVEN", name: "Even cup", category: "kitchen", priceCents: 107 },
  { sku: "CUP", name: "Cup", category: "kitchen", priceCents: 1000 },
  { sku: "POT", name: "Pot", category: "kitchen", priceCents: 5450 },
  { sku: "FIFTY", name: "Fifty", category: "home", priceCents: 5000 },
  { sku: "HUNDRED", name: "Hundred", category: "home", priceCents: 10000 },
  { sku: "CANDLE", name: "Beeswax candle", category: "home", priceCents: 299 },
  { sku: "TEN", name: "Ten cents", category: "paper", priceCents: 10 },
]);

const NOON = new Date("2026-03-14T11:00:00Z");
const LATER = new Date("2026-04-14T11:00:00Z");
const MARCH = { firstDay: "2026-03-01", lastDay: "2026-03-31" };
const YEAR = { firstDay: "2026-01-01", lastDay: "2026-12-31" };
const EVER = { firstDay: "2000-01-01", lastDay: "2999-12-31" };
const GOLD = { tier: "gold", lastDay: "2026-12-31" };
const SILVER = { tier: "silver", lastDay: "2026-12-31" };

const coupons = [
  { code: "THANKS5", kind: "amount", value: 500, stacks: true, ...YEAR },
  { code: "MINUS30", kind: "amount", value: 3000, stacks: true, ...YEAR },
  { code: "Tea15", kind: "percent", value: 15, category: "tea", stacks: true, ...MARCH },
  { code: "TEN10", kind: "percent", value: 10, stacks: true, ...YEAR },
  { code: "HALF50", kind: "percent", value: 50, stacks: true, ...YEAR },
  { code: "MOST60", kind: "percent", value: 60, stacks: true, ...YEAR },
  { code: "ALL100", kind: "percent", value: 100, stacks: true, ...YEAR },
  { code: "BIG20", kind: "percent", value: 20, minimumCents: 10000, stacks: true, ...YEAR },
  { code: "SOLO30", kind: "percent", value: 30, stacks: false, ...YEAR },
  { code: "PLAIN7", kind: "amount", value: 700, ...YEAR },
  { code: "SOLOMIN", kind: "percent", value: 30, minimumCents: 5000, ...YEAR },
  { code: "TEASOLO", kind: "percent", value: 10, category: "tea", ...YEAR },
  { code: "FREESHIP", kind: "shipping", value: 0, ...YEAR },
  { code: "SHIP2", kind: "shipping", value: 0, ...YEAR },
  { code: "SHIPMIN", kind: "shipping", value: 0, minimumCents: 2000, ...YEAR },
  { code: "MARCH1", kind: "percent", value: 10, stacks: true, ...MARCH },
  { code: "ONEDAY", kind: "amount", value: 100, stacks: true, firstDay: "2026-07-10", lastDay: "2026-07-10" },
  { code: "OLDTEA", kind: "percent", value: 10, category: "tea", minimumCents: 9000, firstDay: "2025-01-01", lastDay: "2025-02-01" },
  { code: "MINTEA", kind: "percent", value: 10, category: "tea", minimumCents: 9000, stacks: true, ...YEAR },
  { code: "EVER3", kind: "amount", value: 300, stacks: true, ...EVER },
];

const failures = [];

function rule(name, body) {
  try {
    body();
  } catch (error) {
    const text = String(error?.message ?? error).split("\n").filter(Boolean).slice(0, 6).join(" ");
    failures.push(`${name}: ${text.slice(0, 220)}`);
  }
}

function fill(items) {
  const cart = new Cart(catalog, coupons);
  for (const [sku, quantity] of Object.entries(items)) {
    cart.add(sku, quantity);
  }
  return cart;
}

function cartWith(items, codes, now = NOON) {
  const cart = fill(items);
  for (const code of codes) {
    const result = cart.applyCoupon(code, now);
    assert.equal(result.ok, true, `${code} was refused with ${result.reason}`);
  }
  return cart;
}

function refusal(cart, code, now = NOON) {
  const before = JSON.stringify([cart.coupons(), cart.snapshot()]);
  const result = cart.applyCoupon(code, now);
  assert.equal(result.ok, false, `${code} was accepted`);
  assert.equal(JSON.stringify([cart.coupons(), cart.snapshot()]), before, "a refused coupon changed the cart");
  return result.reason;
}

const price = (cart, options = {}) => priceCart(cart, { now: NOON, ...options });
const taken = (totals) => totals.coupons.map((entry) => [entry.code, entry.amountCents + 0]);
const unused = (totals) => totals.unusedCoupons.map((entry) => [entry.code, entry.reason]);
const receiptRows = (cart, options = {}) => {
  const now = options.now ?? NOON;
  return renderReceipt(price(cart, options), now).split("\n");
};
const line = (label, amount) => `${label.padEnd(39 - amount.length)} ${amount}`;

rule("applying returns the code of the list", () => {
  const cart = fill({ GREEN: 1 });
  assert.deepEqual(cart.applyCoupon("  tEA15 ", NOON), { ok: true, code: "Tea15" });
  assert.deepEqual(cart.coupons(), ["Tea15"]);
});

rule("codes keep the order in which they were applied", () => {
  const cart = cartWith({ GREEN: 9 }, ["freeship", "thanks5", "ten10"]);
  assert.deepEqual(cart.coupons(), ["FREESHIP", "THANKS5", "TEN10"]);
});

rule("reason unknown", () => {
  assert.equal(refusal(fill({ CUP: 1 }), "NOPE"), "unknown");
  assert.equal(refusal(fill({ CUP: 1 }), ""), "unknown");
  const plain = new Cart(catalog);
  plain.add("CUP");
  assert.equal(refusal(plain, "THANKS5"), "unknown");
  assert.deepEqual(plain.coupons(), []);
});

rule("reason already-applied comes before the dates and the fit", () => {
  const cart = cartWith({ GREEN: 1, CUP: 1 }, ["Tea15"]);
  assert.equal(refusal(cart, " TEA15"), "already-applied");
  assert.equal(refusal(cart, "tea15", LATER), "already-applied");
  cart.remove("GREEN");
  assert.equal(refusal(cart, "tea15"), "already-applied");
});

rule("the first day begins at midnight in the shop", () => {
  assert.equal(refusal(fill({ CUP: 1 }), "MARCH1", new Date("2026-02-28T22:59:59Z")), "not-started");
  cartWith({ CUP: 1 }, ["MARCH1"], new Date("2026-02-28T23:00:00Z"));
});

rule("the last day ends at midnight in the shop", () => {
  cartWith({ CUP: 1 }, ["MARCH1"], new Date("2026-03-31T21:59:59Z"));
  assert.equal(refusal(fill({ CUP: 1 }), "MARCH1", new Date("2026-03-31T22:00:00Z")), "expired");
});

rule("a coupon of one day is valid the whole day", () => {
  cartWith({ CUP: 1 }, ["ONEDAY"], new Date("2026-07-09T22:00:00Z"));
  cartWith({ CUP: 1 }, ["ONEDAY"], new Date("2026-07-10T21:59:59Z"));
  assert.equal(refusal(fill({ CUP: 1 }), "ONEDAY", new Date("2026-07-09T21:59:59Z")), "not-started");
  assert.equal(refusal(fill({ CUP: 1 }), "ONEDAY", new Date("2026-07-10T22:00:00Z")), "expired");
});

rule("without now the current moment counts", () => {
  const cart = fill({ CUP: 1 });
  assert.deepEqual(cart.applyCoupon("EVER3"), { ok: true, code: "EVER3" });
  assert.equal(fill({ GREEN: 1 }).applyCoupon("OLDTEA").reason, "expired");
  assert.deepEqual(taken(priceCart(cart)), [["EVER3", 300]]);
});

rule("reason no-match", () => {
  assert.equal(refusal(fill({ CUP: 1 }), "TEA15"), "no-match");
  assert.equal(refusal(fill({}), "THANKS5"), "no-match");
  assert.equal(refusal(fill({}), "FREESHIP"), "no-match");
});

rule("the order of the reasons", () => {
  assert.equal(refusal(fill({ CUP: 1 }), "OLDTEA"), "expired");
  assert.equal(refusal(fill({ CUP: 1 }), "MINTEA"), "no-match");
  assert.equal(refusal(fill({}), "BIG20"), "no-match");
  assert.equal(refusal(cartWith({ CUP: 1 }, ["SOLO30"]), "BIG20"), "minimum");
  assert.equal(refusal(cartWith({ CUP: 1 }, ["SOLO30"]), "TEA15"), "no-match");
});

rule("the minimum is enough when it is reached exactly", () => {
  cartWith({ HUNDRED: 1 }, ["BIG20"]);
  assert.equal(refusal(fill({ CUP: 9, CANDLE: 3 }), "BIG20"), "minimum");
});

rule("the minimum looks at the subtotal after the bulk discount", () => {
  assert.equal(refusal(fill({ CUP: 10 }), "BIG20"), "minimum");
  cartWith({ CUP: 12 }, ["BIG20"]);
});

rule("the minimum ignores the category and other coupons", () => {
  cartWith({ GREEN: 1, HUNDRED: 1 }, ["MINTEA"]);
  cartWith({ HUNDRED: 1 }, ["THANKS5", "TEN10", "BIG20"]);
});

rule("coupons go together only if both stack", () => {
  assert.equal(refusal(cartWith({ CUP: 1 }, ["THANKS5"]), "SOLO30"), "not-stackable");
  assert.equal(refusal(cartWith({ CUP: 1 }, ["SOLO30"]), "THANKS5"), "not-stackable");
  assert.equal(refusal(cartWith({ CUP: 1 }, ["PLAIN7"]), "TEN10"), "not-stackable");
  assert.equal(refusal(cartWith({ CUP: 1 }, ["SOLO30"]), "PLAIN7"), "not-stackable");
  assert.equal(refusal(cartWith({ CUP: 1 }, ["TEN10", "THANKS5"]), "PLAIN7"), "not-stackable");
  cartWith({ CUP: 1 }, ["THANKS5", "TEN10", "HALF50"]);
});

rule("a shipping coupon goes with everything, but only one", () => {
  const cart = cartWith({ CUP: 1 }, ["SOLO30", "FREESHIP"]);
  assert.equal(refusal(cart, "SHIP2"), "not-stackable");
  cartWith({ CUP: 1 }, ["FREESHIP", "PLAIN7"]);
  cartWith({ CUP: 1 }, ["FREESHIP", "TEN10", "THANKS5"]);
});

rule("removing a coupon", () => {
  const cart = cartWith({ CUP: 1 }, ["SOLO30", "FREESHIP"]);
  assert.equal(cart.removeCoupon("THANKS5"), false);
  assert.equal(cart.removeCoupon("NOPE"), false);
  assert.equal(cart.removeCoupon("  solo30 "), true);
  assert.equal(cart.removeCoupon("SOLO30"), false);
  assert.deepEqual(cart.coupons(), ["FREESHIP"]);
  assert.equal(cart.applyCoupon("THANKS5", NOON).ok, true);
});

rule("clear takes the coupons out", () => {
  const cart = cartWith({ CUP: 1 }, ["SOLO30", "FREESHIP"]);
  cart.clear();
  assert.deepEqual(cart.coupons(), []);
  cart.add("CUP");
  assert.deepEqual(price(cart).coupons, []);
  assert.deepEqual(price(cart).unusedCoupons, []);
});

rule("the snapshot has the coupons only when there are any", () => {
  const cart = cartWith({ CUP: 2 }, ["freeship", "tHANKS5"]);
  assert.deepEqual(JSON.parse(JSON.stringify(cart.snapshot())), {
    items: [{ sku: "CUP", quantity: 2 }],
    coupons: ["FREESHIP", "THANKS5"],
  });
  assert.deepEqual(Object.keys(fill({ CUP: 2 }).snapshot()), ["items"]);
  cart.removeCoupon("FREESHIP");
  cart.removeCoupon("THANKS5");
  assert.deepEqual(Object.keys(cart.snapshot()), ["items"]);
});

rule("restore puts the coupons back without checking them", () => {
  const cart = cartWith({ GREEN: 1, HUNDRED: 1 }, ["THANKS5", "BIG20", "Tea15"]);
  cart.remove("HUNDRED");
  cart.remove("GREEN");
  cart.add("CUP");
  const stored = JSON.parse(JSON.stringify(cart.snapshot()));
  const restored = Cart.restore(catalog, stored, coupons);
  assert.deepEqual(restored.coupons(), ["THANKS5", "BIG20", "Tea15"]);
  assert.deepEqual(unused(price(restored)), [["BIG20", "minimum"], ["Tea15", "no-match"]]);
});

rule("restore drops codes that left the list and takes old snapshots", () => {
  const stored = { items: [{ sku: "CUP", quantity: 1 }], coupons: ["GONE1", "THANKS5", "GONE2"] };
  assert.deepEqual(Cart.restore(catalog, stored, coupons).coupons(), ["THANKS5"]);
  assert.deepEqual(Cart.restore(catalog, stored).coupons(), []);
  const old = Cart.restore(catalog, { items: [{ sku: "CUP", quantity: 1 }] }, coupons);
  assert.deepEqual(old.coupons(), []);
  assert.equal(old.applyCoupon("THANKS5", NOON).ok, true);
});

rule("percent coupons are calculated side by side", () => {
  const totals = price(cartWith({ HUNDRED: 1 }, ["TEN10", "BIG20"]));
  assert.deepEqual(taken(totals), [["TEN10", 1000], ["BIG20", 2000]]);
  assert.equal(totals.totalCents, 7000);
});

rule("percent coupons come before amount coupons", () => {
  const totals = price(cartWith({ HUNDRED: 1 }, ["FREESHIP", "MINUS30", "TEN10", "THANKS5", "HALF50"]));
  assert.deepEqual(taken(totals), [
    ["TEN10", 1000],
    ["HALF50", 5000],
    ["MINUS30", 3000],
    ["THANKS5", 500],
    ["FREESHIP", 490],
  ]);
  assert.equal(totals.totalCents, 500);
});

rule("a percent coupon is rounded once, half a cent up", () => {
  assert.deepEqual(taken(price(cartWith({ ODD: 1, EVEN: 1 }, ["HALF50"]))), [["HALF50", 105]]);
  assert.deepEqual(taken(price(cartWith({ ODD: 1 }, ["HALF50"]))), [["HALF50", 52]]);
  assert.deepEqual(taken(price(cartWith({ MINT: 1 }, ["TEN10"]))), [["TEN10", 34]]);
});

rule("a coupon of a category takes only from that category, after the bulk discount", () => {
  const totals = price(cartWith({ GREEN: 10, MINT: 1, CUP: 1 }, ["TEA15"]));
  assert.deepEqual(taken(totals), [["Tea15", 712]]);
  assert.equal(totals.subtotalCents, 5745);
});

rule("no coupon takes more than what is left", () => {
  const totals = price(cartWith({ HUNDRED: 1 }, ["THANKS5", "MOST60", "HALF50"]), { member: GOLD });
  assert.deepEqual(taken(totals), [["MOST60", 6000], ["HALF50", 4000], ["THANKS5", 0]]);
  assert.equal(totals.memberDiscountCents + 0, 0);
  assert.equal(totals.shippingCents, 490);
  assert.equal(totals.totalCents, 490);
  assert.deepEqual(unused(totals), []);
  assert.deepEqual(taken(price(cartWith({ CUP: 1 }, ["MINUS30"]))), [["MINUS30", 1000]]);
});

rule("the member discount is calculated from what the coupons left", () => {
  const totals = price(cartWith({ CUP: 3 }, ["TEN10", "THANKS5"]), { member: GOLD });
  assert.equal(totals.memberPercent, 5);
  assert.equal(totals.memberDiscountCents, 110);
  assert.equal(totals.totalCents, 3000 - 300 - 500 - 110 + 490);
});

rule("an active coupon that does not stack replaces the member discount", () => {
  for (const [code, off] of [["SOLO30", 900], ["PLAIN7", 700]]) {
    const totals = price(cartWith({ CUP: 3 }, [code]), { member: SILVER });
    assert.equal(totals.memberPercent, 0);
    assert.equal(totals.memberDiscountCents + 0, 0);
    assert.equal(totals.totalCents, 3000 - off + 490);
  }
});

rule("an unused coupon and a shipping coupon leave the member discount alone", () => {
  const cart = cartWith({ POT: 1, CUP: 1 }, ["SOLOMIN", "FREESHIP"]);
  assert.equal(price(cart, { member: SILVER }).memberPercent, 0);
  cart.remove("POT");
  const totals = price(cart, { member: SILVER });
  assert.equal(totals.memberPercent, 3);
  assert.equal(totals.memberDiscountCents, 30);
  assert.deepEqual(unused(totals), [["SOLOMIN", "minimum"]]);
  assert.deepEqual(taken(totals), [["FREESHIP", 490]]);
  assert.equal(refusal(cart, "THANKS5"), "not-stackable");
  assert.equal(refusal(cart, "SOLOMIN"), "already-applied");
});

rule("free shipping compares what the coupons left, before the member discount", () => {
  assert.equal(price(cartWith({ POT: 1 }, ["THANKS5"])).shippingCents, 490);
  assert.equal(price(cartWith({ POT: 1, ODD: 1 }, ["THANKS5"]), { member: GOLD }).shippingCents, 0);
  assert.equal(price(cartWith({ FIFTY: 1, CUP: 1 }, ["THANKS5"]), { member: GOLD }).shippingCents, 0);
  const exact = price(cartWith({ FIFTY: 1, GREEN: 1, TEN: 1 }, ["THANKS5"]), { member: GOLD });
  assert.equal(exact.shippingCents, 0);
});

rule("the shipping coupon", () => {
  const standard = price(cartWith({ CUP: 1 }, ["FREESHIP"]));
  assert.equal(standard.shippingCents, 490);
  assert.deepEqual(taken(standard), [["FREESHIP", 490]]);
  assert.equal(standard.totalCents, 1000);
  const express = price(cartWith({ HUNDRED: 1 }, ["FREESHIP"]), { shipping: "express" });
  assert.equal(express.shippingCents, 1250);
  assert.deepEqual(taken(express), [["FREESHIP", 490]]);
  assert.equal(express.totalCents, 10760);
  const free = price(cartWith({ HUNDRED: 1 }, ["FREESHIP"]));
  assert.deepEqual(taken(free), [["FREESHIP", 0]]);
  assert.deepEqual(unused(free), []);
});

rule("a coupon is checked again every time the cart is priced", () => {
  const cart = cartWith({ GREEN: 1, HUNDRED: 1 }, ["BIG20", "TEA15", "FREESHIP"]);
  assert.deepEqual(unused(price(cart)), []);
  cart.remove("HUNDRED");
  assert.deepEqual(unused(price(cart)), [["BIG20", "minimum"]]);
  assert.deepEqual(unused(price(cart, { now: LATER })), [["BIG20", "minimum"], ["Tea15", "expired"]]);
  assert.deepEqual(unused(price(cart, { now: new Date("2025-12-31T12:00:00Z") })), [
    ["BIG20", "not-started"],
    ["Tea15", "not-started"],
    ["FREESHIP", "not-started"],
  ]);
  cart.remove("GREEN");
  assert.deepEqual(unused(price(cart)), [["BIG20", "no-match"], ["Tea15", "no-match"], ["FREESHIP", "no-match"]]);
  assert.equal(price(cart).totalCents, 0);
  assert.deepEqual(cart.coupons(), ["BIG20", "Tea15", "FREESHIP"]);
  cart.add("GREEN");
  cart.add("HUNDRED");
  assert.deepEqual(unused(price(cart)), []);
});

rule("the VAT is part of the new total", () => {
  const totals = price(cartWith({ CUP: 3 }, ["TEN10", "FREESHIP"]));
  assert.equal(totals.totalCents, 2700);
  assert.equal(totals.vatCents, 450);
  assert.equal(totals.subtotalCents, 3000);
});

rule("a cart without coupons has two empty arrays", () => {
  const totals = price(fill({ CUP: 1 }));
  assert.deepEqual(totals.coupons, []);
  assert.deepEqual(totals.unusedCoupons, []);
});

rule("the receipt of the document", () => {
  const cart = cartWith({ GREEN: 2, CANDLE: 10, HUNDRED: 1 }, ["THANKS5", "TEA15", "FREESHIP", "BIG20"]);
  cart.remove("HUNDRED");
  assert.deepEqual(receiptRows(cart, { member: GOLD }), [
    "KORB & KERN",
    "2026-03-14",
    "-".repeat(40),
    "2 x Green tea                       9.80",
    "10 x Beeswax candle                29.90",
    "  bulk discount 10%                -2.99",
    "-".repeat(40),
    "Subtotal                           36.71",
    "Coupon Tea15 15% on tea            -1.47",
    "Coupon THANKS5                     -5.00",
    "Member discount 5%                 -1.51",
    "Shipping (standard)                 4.90",
    "Coupon FREESHIP                    -4.90",
    "-".repeat(40),
    "Total                              28.73",
    "incl. 20% VAT                       4.79",
    "You saved                          15.87",
    "Not used: BIG20, needs 100.00",
  ]);
});

rule("the receipt: percent without a category, no member row, zero amounts", () => {
  const cart = cartWith({ CUP: 1 }, ["THANKS5", "ALL100", "FREESHIP"]);
  const rows = receiptRows(cart, { shipping: "express" });
  assert.deepEqual(rows.slice(5), [
    line("Subtotal", "10.00"),
    line("Coupon ALL100 100%", "-10.00"),
    line("Coupon THANKS5", "0.00"),
    line("Shipping (express)", "12.50"),
    line("Coupon FREESHIP", "-4.90"),
    "-".repeat(40),
    line("Total", "7.60"),
    line("incl. 20% VAT", "1.27"),
    line("You saved", "14.90"),
  ]);
  const solo = receiptRows(cartWith({ CUP: 1 }, ["SOLO30"]), { member: GOLD });
  assert.equal(solo.some((row) => row.startsWith("Member discount")), false);
});

rule("the receipt: You saved only with an active coupon, also when it is zero", () => {
  const free = receiptRows(cartWith({ HUNDRED: 1 }, ["FREESHIP"]));
  assert.equal(free.at(-1), line("You saved", "0.00"));
  assert.ok(free.includes(line("Coupon FREESHIP", "0.00")), "a free coupon has no row with 0.00");
  const cart = cartWith({ HUNDRED: 1, CANDLE: 10 }, ["BIG20"]);
  cart.remove("HUNDRED");
  const rows = receiptRows(cart, { member: GOLD });
  assert.equal(rows.at(-1), "Not used: BIG20, needs 100.00");
  assert.equal(rows.some((row) => row.startsWith("You saved")), false);
});

rule("the receipt: the reasons of unused coupons", () => {
  const cart = cartWith({ GREEN: 1, HUNDRED: 1 }, ["SHIPMIN", "TEA15", "BIG20", "MARCH1"]);
  cart.remove("HUNDRED");
  assert.deepEqual(receiptRows(cart, { now: LATER }).slice(-4), [
    "Not used: SHIPMIN, needs 20.00",
    "Not used: Tea15, expired",
    "Not used: BIG20, needs 100.00",
    "Not used: MARCH1, expired",
  ]);
  cart.remove("GREEN");
  cart.add("CUP");
  assert.ok(receiptRows(cart).includes("Not used: Tea15, no matching products"), "no-match text");
  const early = receiptRows(cart, { now: new Date("2026-02-01T11:00:00Z") });
  assert.ok(early.includes("Not used: Tea15, not valid yet"), "not-started text");
});

for (const failure of failures) {
  console.log(failure);
}
process.exit(failures.length > 0 ? 1 : 0);
