import { lastBusyDay } from "./availability.ts";
import { formatDay, monthRange, shiftDays } from "./days.ts";
import type { Store } from "./store.ts";

export type CalendarDay = {
  day: string;
  rental: string | null;
};

export type Calendar = {
  tool: string;
  month: string;
  days: CalendarDay[];
};

export function calendarFor(store: Store, toolId: string, month: string | null): Calendar {
  const tool = store.tool(toolId);
  const { first, last } = monthRange(month);
  const rentals = store.rentalsOf(tool.id);
  const days: CalendarDay[] = [];
  for (const day = new Date(first); day <= last; shiftDays(day, 1)) {
    const present = rentals.filter(
      (rental) => rental.from <= day && day <= lastBusyDay(rental),
    );
    if (present.length > 1) {
      const ids = present.map((rental) => rental.id).join(" and ");
      throw new Error(`${tool.id} is booked twice on ${formatDay(day)}: ${ids}`);
    }
    days.push({ day: formatDay(day), rental: present[0]?.id ?? null });
  }
  return { tool: tool.id, month: formatDay(first).slice(0, 7), days };
}
