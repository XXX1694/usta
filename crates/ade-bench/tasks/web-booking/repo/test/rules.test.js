import assert from "node:assert/strict";
import { test } from "node:test";
import { formatEuro, isEmail, totalCents } from "../rules.js";

test("amounts have a euro sign and two decimals", () => {
  assert.equal(formatEuro(0), "€0.00");
  assert.equal(formatEuro(14965), "€149.65");
});

test("without a tour there is nothing to pay", () => {
  assert.equal(totalCents({ tour: "", adults: 2, children: 0, lunch: false }), 0);
});

test("adults and children have their own prices", () => {
  assert.equal(totalCents({ tour: "harbour", adults: 2, children: 1, lunch: false }), 4600);
  assert.equal(totalCents({ tour: "sunset", adults: 1, children: 2, lunch: false }), 7000);
});

test("a group gets ten percent off", () => {
  assert.equal(totalCents({ tour: "island", adults: 10, children: 0, lunch: false }), 37800);
});

test("an address needs an at sign", () => {
  assert.equal(isEmail("ann@example.org"), true);
  assert.equal(isEmail("ann"), false);
});
