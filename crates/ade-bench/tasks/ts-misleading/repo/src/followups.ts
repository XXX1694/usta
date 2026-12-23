import { daysFromTo, formatDay, shiftDays } from "./days.ts";
import type { Store } from "./store.ts";

export const GRACE_DAYS = 2;

export type Overdue = {
  rental: string;
  customer: string;
  tool: string;
  daysLate: number;
};

export type Reminder = {
  rental: string;
  customer: string;
  text: string;
};

export function overdueRentals(store: Store, today: Date): Overdue[] {
  return store
    .allRentals()
    .filter((rental) => !rental.returnedOn)
    .map((rental) => ({
      rental: rental.id,
      customer: rental.customer,
      tool: store.tool(rental.toolId).name,
      daysLate: daysFromTo(rental.to, today),
      limit: shiftDays(rental.to, GRACE_DAYS),
    }))
    .filter((entry) => entry.limit < today)
    .map(({ limit, ...entry }) => entry);
}

export function pickupReminders(store: Store, today: Date): Reminder[] {
  const reminders: Reminder[] = [];
  for (const rental of store.allRentals()) {
    const pickup = formatDay(rental.from);
    const remindOn = shiftDays(rental.from, -1);
    if (formatDay(remindOn) === formatDay(today)) {
      const tool = store.tool(rental.toolId);
      reminders.push({
        rental: rental.id,
        customer: rental.customer,
        text: `${tool.name} is ready for you on ${pickup}`,
      });
    }
  }
  return reminders;
}
