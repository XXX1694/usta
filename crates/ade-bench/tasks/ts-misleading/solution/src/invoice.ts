import { daysFromTo, formatDay } from "./days.ts";
import type { Extra, Rental, Tool } from "./types.ts";

export const LATE_PERCENT = 150;

export type Invoice = {
  rental: string;
  customer: string;
  lines: Extra[];
  totalCents: number;
};

function plural(count: number): string {
  return count === 1 ? "1 day" : `${count} days`;
}

export function invoiceFor(rental: Rental, tool: Tool): Invoice {
  const rentedDays = daysFromTo(rental.from, rental.to) + 1;
  const lateDays = rental.returnedOn ? daysFromTo(rental.to, rental.returnedOn) : 0;
  const lines = [...rental.extras];
  if (lateDays > 0) {
    lines.push({
      text: `late return, ${plural(lateDays)}`,
      cents: Math.round((lateDays * tool.dayCents * LATE_PERCENT) / 100),
    });
  }
  const rent = {
    text: `${tool.name}, ${plural(rentedDays)} from ${formatDay(rental.from)}`,
    cents: rentedDays * tool.dayCents,
  };
  const all = [rent, ...lines];
  return {
    rental: rental.id,
    customer: rental.customer,
    lines: all,
    totalCents: all.reduce((total, line) => total + line.cents, 0),
  };
}
