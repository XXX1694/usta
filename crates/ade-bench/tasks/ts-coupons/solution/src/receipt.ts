import { shopDay } from "./days.ts";
import { formatCents, sum } from "./money.ts";
import {
  BULK_PERCENT,
  VAT_PERCENT,
  type ActiveCoupon,
  type PricedLine,
  type Totals,
  type UnusedCoupon,
} from "./pricing.ts";

export const RECEIPT_WIDTH = 40;

const RULE = "-".repeat(RECEIPT_WIDTH);

function row(label: string, cents: number): string {
  const amount = formatCents(cents);
  const room = RECEIPT_WIDTH - amount.length - 1;
  return `${label.slice(0, room).padEnd(room)} ${amount}`;
}

function lineRows(line: PricedLine): string[] {
  const rows = [row(`${line.quantity} x ${line.name}`, line.grossCents)];
  if (line.bulkDiscountCents > 0) {
    rows.push(row(`  bulk discount ${BULK_PERCENT}%`, -line.bulkDiscountCents));
  }
  return rows;
}

function memberRows(totals: Totals): string[] {
  if (totals.memberPercent === 0) {
    return [];
  }
  return [row(`Member discount ${totals.memberPercent}%`, -totals.memberDiscountCents)];
}

function couponLabel({ code, kind, value, category }: ActiveCoupon): string {
  if (kind !== "percent") {
    return `Coupon ${code}`;
  }
  return category ? `Coupon ${code} ${value}% on ${category}` : `Coupon ${code} ${value}%`;
}

function couponRows(coupons: ActiveCoupon[]): string[] {
  return coupons.map((coupon) => row(couponLabel(coupon), -coupon.amountCents));
}

function savedRows(totals: Totals): string[] {
  if (totals.coupons.length === 0) {
    return [];
  }
  const savedCents =
    sum(totals.lines.map((line) => line.bulkDiscountCents)) +
    sum(totals.coupons.map((coupon) => coupon.amountCents)) +
    totals.memberDiscountCents;
  return [row("You saved", savedCents)];
}

function unusedText({ reason, minimumCents }: UnusedCoupon): string {
  switch (reason) {
    case "not-started":
      return "not valid yet";
    case "expired":
      return "expired";
    case "no-match":
      return "no matching products";
    case "minimum":
      return `needs ${formatCents(minimumCents)}`;
  }
}

export function renderReceipt(totals: Totals, now: Date = new Date()): string {
  const onShipping = totals.coupons.filter((coupon) => coupon.kind === "shipping");
  const onGoods = totals.coupons.filter((coupon) => coupon.kind !== "shipping");
  return [
    "KORB & KERN",
    shopDay(now),
    RULE,
    ...totals.lines.flatMap(lineRows),
    RULE,
    row("Subtotal", totals.subtotalCents),
    ...couponRows(onGoods),
    ...memberRows(totals),
    row(`Shipping (${totals.shipping})`, totals.shippingCents),
    ...couponRows(onShipping),
    RULE,
    row("Total", totals.totalCents),
    row(`incl. ${VAT_PERCENT}% VAT`, totals.vatCents),
    ...savedRows(totals),
    ...totals.unusedCoupons.map((coupon) => `Not used: ${coupon.code}, ${unusedText(coupon)}`),
  ].join("\n");
}
