# Korb & Kern

The checkout library of a small shop in Vienna: a cart, its price, its receipt.

```ts
const cart = new Cart(shopCatalog);
cart.add("TEA-GREEN", 2);
const totals = priceCart(cart, { member, shipping: "standard", now });
console.log(renderReceipt(totals, now));
```

- Money is always a whole number of cents. Prices include 20% VAT.
- A day is a calendar day in the time zone of the shop, written `YYYY-MM-DD`.
- Ten or more of one product are 10% cheaper.
- Members pay less for the goods: silver 3%, gold 5%, up to and including the last day of the membership.
- Standard shipping costs 4.90 and is free from 50.00. Express costs 12.50 and is never free.
- A receipt is 40 characters wide.

Run the tests with `node --test`. Node runs the TypeScript files as they are, there is no build step and there are no packages.

`docs/coupons.md` describes coupon codes, the next thing to build.
