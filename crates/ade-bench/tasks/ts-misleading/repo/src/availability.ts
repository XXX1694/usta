import { formatDay, shiftDays } from "./days.ts";
import type { Store } from "./store.ts";
import type { Rental } from "./types.ts";

export function lastBusyDay(rental: Rental): Date {
  return rental.returnedOn ?? rental.to;
}

function overlaps(rental: Rental, from: Date, to: Date): boolean {
  return rental.from <= to && from <= lastBusyDay(rental);
}

export function firstTakenDay(
  store: Store,
  toolId: string,
  from: Date,
  to: Date,
  exceptId?: string,
): string | undefined {
  const rival = store
    .rentalsOf(toolId)
    .find((rental) => rental.id !== exceptId && overlaps(rental, from, to));
  if (!rival) {
    return undefined;
  }
  return formatDay(rival.from > from ? rival.from : from);
}

export function nextFreeDay(store: Store, toolId: string, today: Date): Date {
  let free = new Date(today);
  for (const rental of store.rentalsOf(toolId)) {
    if (overlaps(rental, free, free)) {
      free = shiftDays(new Date(lastBusyDay(rental)), 1);
    }
  }
  return free;
}
