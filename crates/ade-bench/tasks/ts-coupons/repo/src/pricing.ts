import type { Cart, CartLine } from "./cart.ts";
import { memberPercentOn, type Member } from "./members.ts";
import { percentOf, sum } from "./money.ts";
import { shippingPrice, type ShippingMethod } from "./shipping.ts";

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

export type PricingOptions = {
  member?: Member;
  shipping?: ShippingMethod;
  now?: Date;
};

export type Totals = {
  lines: PricedLine[];
  subtotalCents: number;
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

export function priceCart(cart: Cart, options: PricingOptions = {}): Totals {
  const { member, shipping = "standard", now = new Date() } = options;
  const lines = cart.lines().map(priceLine);
  const subtotalCents = sum(lines.map((line) => line.netCents));
  const memberPercent = memberPercentOn(member, now);
  const memberDiscountCents = percentOf(subtotalCents, memberPercent);
  const shippingCents = cart.isEmpty() ? 0 : shippingPrice(shipping, subtotalCents);
  const totalCents = subtotalCents - memberDiscountCents + shippingCents;
  return {
    lines,
    subtotalCents,
    memberPercent,
    memberDiscountCents,
    shipping,
    shippingCents,
    totalCents,
    vatCents: includedVat(totalCents),
  };
}
