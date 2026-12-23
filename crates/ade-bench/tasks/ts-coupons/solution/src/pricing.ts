import type { Cart, CartLine } from "./cart.ts";
import {
  covers,
  isExclusive,
  misfit,
  type Coupon,
  type MisfitReason,
} from "./coupons.ts";
import { memberPercentOn, type Member } from "./members.ts";
import { percentOf, sum } from "./money.ts";
import { shippingPrice, STANDARD_CENTS, type ShippingMethod } from "./shipping.ts";

export const BULK_QUANTITY = 10;
export const BULK_PERCENT = 10;
export const VAT_PERCENT = 20;

export type PricedLine = {
  sku: string;
  name: string;
  quantity: number;
  grossCents: number;
  bulkDiscountCents: number;
  netCents: number;
};

export type ActiveCoupon = {
  code: string;
  kind: Coupon["kind"];
  value: number;
  category?: string;
  amountCents: number;
};

export type UnusedCoupon = {
  code: string;
  reason: MisfitReason;
  minimumCents: number;
};

export type PricingOptions = {
  member?: Member;
  shipping?: ShippingMethod;
  now?: Date;
};

export type Totals = {
  lines: PricedLine[];
  subtotalCents: number;
  coupons: ActiveCoupon[];
  unusedCoupons: UnusedCoupon[];
  memberPercent: number;
  memberDiscountCents: number;
  shipping: ShippingMethod;
  shippingCents: number;
  totalCents: number;
  vatCents: number;
};

export function priceLine({ product, quantity }: CartLine): PricedLine {
  const grossCents = product.priceCents * quantity;
  const bulkDiscountCents =
    quantity >= BULK_QUANTITY ? percentOf(grossCents, BULK_PERCENT) : 0;
  return {
    sku: product.sku,
    name: product.name,
    quantity,
    grossCents,
    bulkDiscountCents,
    netCents: grossCents - bulkDiscountCents,
  };
}

export function includedVat(totalCents: number): number {
  return Math.round((totalCents * VAT_PERCENT) / (100 + VAT_PERCENT));
}

export function subtotalOf(lines: CartLine[]): number {
  return sum(lines.map((line) => priceLine(line).netCents));
}

function goodsDiscount(coupon: Coupon, lines: CartLine[]): number {
  if (coupon.kind === "amount") {
    return coupon.value;
  }
  const covered = lines.filter((line) => covers(coupon, line.product.category));
  return percentOf(subtotalOf(covered), coupon.value);
}

function activate(coupon: Coupon, amountCents: number): ActiveCoupon {
  const { code, kind, value, category } = coupon;
  return { code, kind, value, category, amountCents };
}

function takeFromGoods(coupons: Coupon[], lines: CartLine[]): ActiveCoupon[] {
  let leftCents = subtotalOf(lines);
  const inOrder = [
    ...coupons.filter((coupon) => coupon.kind === "percent"),
    ...coupons.filter((coupon) => coupon.kind === "amount"),
  ];
  return inOrder.map((coupon) => {
    const amountCents = Math.min(leftCents, goodsDiscount(coupon, lines));
    leftCents -= amountCents;
    return activate(coupon, amountCents);
  });
}

export function priceCart(cart: Cart, options: PricingOptions = {}): Totals {
  const { member, shipping = "standard", now = new Date() } = options;
  const cartLines = cart.lines();
  const subtotalCents = subtotalOf(cartLines);
  const active: Coupon[] = [];
  const unusedCoupons: UnusedCoupon[] = [];
  for (const coupon of cart.appliedCoupons()) {
    const reason = misfit(coupon, cartLines, subtotalCents, now);
    if (reason) {
      const { code, minimumCents = 0 } = coupon;
      unusedCoupons.push({ code, reason, minimumCents });
    } else {
      active.push(coupon);
    }
  }
  const goodsCoupons = takeFromGoods(active, cartLines);
  const goodsCents = subtotalCents - sum(goodsCoupons.map((coupon) => coupon.amountCents));
  const memberPercent = active.some(isExclusive) ? 0 : memberPercentOn(member, now);
  const memberDiscountCents = percentOf(goodsCents, memberPercent);
  const shippingCents = cart.isEmpty() ? 0 : shippingPrice(shipping, goodsCents);
  const shippingCoupons = active
    .filter((coupon) => coupon.kind === "shipping")
    .map((coupon) => activate(coupon, Math.min(shippingCents, STANDARD_CENTS)));
  const shippingOffCents = sum(shippingCoupons.map((coupon) => coupon.amountCents));
  const totalCents = goodsCents - memberDiscountCents + shippingCents - shippingOffCents;
  return {
    lines: cartLines.map(priceLine),
    subtotalCents,
    coupons: [...goodsCoupons, ...shippingCoupons],
    unusedCoupons,
    memberPercent,
    memberDiscountCents,
    shipping,
    shippingCents,
    totalCents,
    vatCents: includedVat(totalCents),
  };
}
