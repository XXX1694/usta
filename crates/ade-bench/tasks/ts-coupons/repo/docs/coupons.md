# Coupon codes

Customers can type coupon codes into the cart. This document says exactly how they work. A cart without coupons must behave as it does today: the same totals, the same receipt to the last character, the same snapshot.

## The coupon list

The shop passes its coupons to the cart as a second, optional argument. Without it the cart knows no coupons.

```ts
new Cart(catalog, coupons);
Cart.restore(catalog, snapshot, coupons);
```

`coupons` is an array of plain objects:

| Field | Meaning |
| - | - |
| `code` | 3 to 12 letters and digits. Unique in the list, also when upper and lower case are ignored. |
| `kind` | `"percent"`, `"amount"` or `"shipping"` |
| `value` | `percent`: whole percent from 1 to 100. `amount`: cents. `shipping`: not used, `0`. |
| `category` | Optional, only for `percent`: the coupon counts only for products of this category. |
| `minimumCents` | Optional: the smallest subtotal the coupon needs. |
| `firstDay`, `lastDay` | The first and the last day on which the coupon is valid, `YYYY-MM-DD`. |
| `stacks` | Optional, only for `percent` and `amount`: `true` if the coupon goes together with other discounts. Left out means `false`. |

## In the cart

| Call | Result |
| - | - |
| `cart.applyCoupon(code, now)` | `{ ok: true, code }` or `{ ok: false, reason }` |
| `cart.removeCoupon(code)` | `true` if the coupon was in the cart and is now gone, otherwise `false` |
| `cart.coupons()` | the codes in the cart, an array of strings, in the order in which they were applied |

- `now` is a `Date` and optional; left out it is the current moment.
- Customers type codes as they like: spaces before and after the code and upper or lower case do not matter, in `applyCoupon` and in `removeCoupon`. Everything the library returns or prints shows the code as it is written in the coupon list.
- A refused coupon leaves the cart as it was.
- `cart.clear()` takes out the coupons too.
- `cart.snapshot()` gets a second field `coupons`, the same array as `cart.coupons()`. The field is there only if the cart has at least one coupon. `Cart.restore` puts these coupons back in the same order without checking them again; a code that is no longer in the coupon list is dropped. A snapshot without the field is restored as before.

### When a coupon is refused

`applyCoupon` checks in this order and returns the first `reason` that is true:

1. `"unknown"`: the code is not in the coupon list.
2. `"already-applied"`: the coupon is in the cart.
3. `"not-started"`: today is before `firstDay`. Today is the day of the shop at `now`.
4. `"expired"`: today is after `lastDay`. On `firstDay` and on `lastDay` themselves the coupon is valid, the whole day.
5. `"no-match"`: no product in the cart belongs to `category`; for a coupon without a category: the cart is empty.
6. `"minimum"`: the subtotal is below `minimumCents`. A subtotal of exactly `minimumCents` is enough. The subtotal is the one on the receipt: all products, whatever the category of the coupon, after the bulk discount and before every other discount.
7. `"not-stackable"`: the coupon cannot join the coupons that are in the cart:
   - Two coupons of the kinds `percent` and `amount` go together only if both have `stacks: true`.
   - A `shipping` coupon goes together with every `percent` and `amount` coupon, whatever their `stacks` says. A cart holds at most one `shipping` coupon.

## In the price

A coupon in the cart can stop fitting: products are taken out, or a day passes. `priceCart` therefore checks every coupon again with reasons 3 to 6, in the same order, at the `now` of its options. A coupon that fails stays in the cart and gives no discount; it is *unused*. It counts again as soon as it fits again. For reasons 2 and 7 an unused coupon is still a coupon in the cart. The other coupons are *active*.

The price is then calculated in this order:

1. **Subtotal**, as today: the products after the bulk discount.
2. **Percent coupons**, in the order in which they were applied. Each one is calculated from the prices after the bulk discount, of all products or of the products of its category. It is never calculated from what another coupon has left. It is rounded once, for the whole coupon and not for each product, to the nearest cent, half a cent up.
3. **Amount coupons**, in the order in which they were applied, also if they were applied before a percent coupon.
4. **Member discount**, calculated from what the coupons have left of the subtotal. While a `percent` or `amount` coupon without `stacks: true` is active there is no member discount: `memberPercent` and `memberDiscountCents` are `0`. An unused coupon and a `shipping` coupon do not touch the member discount.
5. **Shipping**. For free standard shipping, the 50.00 are compared with what the coupons have left of the subtotal, before the member discount.
6. **Shipping coupon**. It takes off the shipping price, but at most 4.90, the price of standard shipping. Express shipping with the coupon therefore costs 7.60. If shipping is free anyway the coupon is active and takes off `0`.
7. **Total** and the VAT in it, as today.

No coupon takes more than what is left of the subtotal. A coupon that finds only a part of its amount left takes that part; if nothing is left it is active and takes off `0`. Shipping is paid also when the coupons have paid for all products.

`priceCart` returns everything it returns today and two more arrays. Both are empty if there is nothing to list.

| Field | Meaning |
| - | - |
| `coupons` | the active coupons in the order of the calculation above: percent, amount, shipping. Every entry has at least `code` and `amountCents`, the cents it has taken off, `0` or more. |
| `unusedCoupons` | the unused coupons in the order in which they were applied. Every entry has at least `code` and `reason`. |

`subtotalCents` is still the subtotal before the coupons and `shippingCents` the shipping price before the shipping coupon.

## On the receipt

`renderReceipt(totals, now)` keeps its arguments. New rows look like the rows of today: text on the left, amount on the right, 40 characters, a discount with a minus sign. A coupon that has taken off nothing is printed with `0.00`, without a minus sign.

- Active percent and amount coupons stand between `Subtotal` and `Member discount`, one row each, in the order of the calculation. The text is `Coupon SPRING10 10%` for a percent coupon, `Coupon TEA15 15% on tea` for a percent coupon with a category and `Coupon THANKS5` for an amount coupon.
- An active shipping coupon stands directly below `Shipping`. The text is `Coupon FREESHIP`.
- If at least one coupon is active, a row `You saved` stands below the VAT, also if it is `0.00`. Its amount has no minus sign. It is the sum of all bulk discounts, all coupons with the shipping coupon, and the member discount.
- The unused coupons are the last lines, one line each, in the order in which they were applied. These lines have no amount on the right:

| Reason | Line |
| - | - |
| `not-started` | `Not used: BIG20, not valid yet` |
| `expired` | `Not used: BIG20, expired` |
| `no-match` | `Not used: BIG20, no matching products` |
| `minimum` | `Not used: BIG20, needs 100.00` with the `minimumCents` of the coupon |

An example: a gold member buys two green teas and ten candles. The cart holds the coupons THANKS5 (5.00 off, stacks), TEA15 (15% on tea, stacks), FREESHIP (shipping) and BIG20 (20%, stacks, from 100.00), applied in this order; BIG20 was applied when the cart was fuller.

```
KORB & KERN
2026-03-14
----------------------------------------
2 x Green tea 100 g                 9.80
10 x Beeswax candle                29.90
  bulk discount 10%                -2.99
----------------------------------------
Subtotal                           36.71
Coupon TEA15 15% on tea            -1.47
Coupon THANKS5                     -5.00
Member discount 5%                 -1.51
Shipping (standard)                 4.90
Coupon FREESHIP                    -4.90
----------------------------------------
Total                              28.73
incl. 20% VAT                       4.79
You saved                          15.87
Not used: BIG20, needs 100.00
```
