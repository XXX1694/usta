import assert from "node:assert/strict";
import { test } from "node:test";
import { Cart } from "../src/cart.ts";
import { shopCatalog } from "../src/catalog.ts";

test("adding a product twice adds up in one line", () => {
  const cart = new Cart(shopCatalog);
  cart.add("CUP");
  cart.add("CUP", 2);
  assert.equal(cart.lines().length, 1);
  assert.equal(cart.count(), 3);
});

test("lines keep the order in which products were added", () => {
  const cart = new Cart(shopCatalog);
  cart.add("POT");
  cart.add("CARD");
  cart.add("POT");
  assert.deepEqual(
    cart.lines().map((line) => line.product.sku),
    ["POT", "CARD"],
  );
});

test("a quantity of zero takes the line out", () => {
  const cart = new Cart(shopCatalog);
  cart.add("CUP", 2);
  cart.setQuantity("CUP", 0);
  assert.equal(cart.isEmpty(), true);
});

test("bad quantities and unknown products are refused", () => {
  const cart = new Cart(shopCatalog);
  assert.throws(() => cart.add("CUP", 0), /bad quantity/);
  assert.throws(() => cart.add("CUP", 1.5), /bad quantity/);
  assert.throws(() => cart.add("SOFA"), /unknown product/);
  assert.throws(() => cart.setQuantity("CUP", 1), /not in the cart/);
});

test("a cart survives a snapshot", () => {
  const cart = new Cart(shopCatalog);
  cart.add("TEA-MINT", 3);
  cart.add("CARD");
  const stored = JSON.parse(JSON.stringify(cart.snapshot()));
  assert.deepEqual(stored, {
    items: [
      { sku: "TEA-MINT", quantity: 3 },
      { sku: "CARD", quantity: 1 },
    ],
  });
  assert.deepEqual(Cart.restore(shopCatalog, stored).lines(), cart.lines());
});

test("a snapshot with a product that is no longer sold loses that line", () => {
  const cart = Cart.restore(shopCatalog, {
    items: [
      { sku: "SOFA", quantity: 1 },
      { sku: "CARD", quantity: 2 },
    ],
  });
  assert.equal(cart.count(), 2);
});
