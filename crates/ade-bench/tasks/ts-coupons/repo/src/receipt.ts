import { shopDay } from "./days.ts";
import { formatCents } from "./money.ts";
import { BULK_PERCENT, VAT_PERCENT, type PricedLine, type Totals } from "./pricing.ts";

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

export function renderReceipt(totals: Totals, now: Date = new Date()): string {
  return [
    "KORB & KERN",
    shopDay(now),
    RULE,
    ...totals.lines.flatMap(lineRows),
    RULE,
    row("Subtotal", totals.subtotalCents),
    ...memberRows(totals),
    row(`Shipping (${totals.shipping})`, totals.shippingCents),
    RULE,
    row("Total", totals.totalCents),
    row(`incl. ${VAT_PERCENT}% VAT`, totals.vatCents),
  ].join("\n");
}
