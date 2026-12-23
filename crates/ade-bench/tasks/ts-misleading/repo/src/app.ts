import { nextFreeDay } from "./availability.ts";
import { addExtra, book, extend, giveBack } from "./bookings.ts";
import { calendarFor } from "./calendar.ts";
import { formatDay } from "./days.ts";
import { overdueRentals, pickupReminders } from "./followups.ts";
import { invoiceFor } from "./invoice.ts";
import { dispatch, type Answer, type Log, type Route } from "./router.ts";
import { Store, type DataFile } from "./store.ts";
import type { Rental, RentalView } from "./types.ts";

export type App = {
  handle(method: string, url: string, input?: Record<string, unknown>): Answer;
};

function viewOf(rental: Rental): RentalView {
  return {
    id: rental.id,
    tool: rental.toolId,
    customer: rental.customer,
    from: formatDay(rental.from),
    to: formatDay(rental.to),
    returnedOn: rental.returnedOn ? formatDay(rental.returnedOn) : null,
    extras: rental.extras,
  };
}

function routesFor(store: Store, today: () => Date): Route[] {
  return [
    {
      method: "GET",
      path: "/tools",
      run: () =>
        store.allTools().map((tool) => ({
          ...tool,
          nextFree: formatDay(nextFreeDay(store, tool.id, today())),
        })),
    },
    {
      method: "GET",
      path: "/calendar/:tool",
      run: ({ params, query }) => calendarFor(store, params[0], query.get("month")),
    },
    {
      method: "GET",
      path: "/rentals",
      run: () => store.allRentals().map(viewOf),
    },
    {
      method: "POST",
      path: "/rentals",
      status: 201,
      run: ({ input }) => viewOf(book(store, input)),
    },
    {
      method: "GET",
      path: "/rentals/:id",
      run: ({ params }) => viewOf(store.rental(params[0])),
    },
    {
      method: "POST",
      path: "/rentals/:id/extend",
      run: ({ params, input }) => viewOf(extend(store, params[0], input)),
    },
    {
      method: "POST",
      path: "/rentals/:id/return",
      run: ({ params, input }) => viewOf(giveBack(store, params[0], input)),
    },
    {
      method: "POST",
      path: "/rentals/:id/extras",
      run: ({ params, input }) => viewOf(addExtra(store, params[0], input)),
    },
    {
      method: "GET",
      path: "/rentals/:id/invoice",
      run: ({ params }) => {
        const rental = store.rental(params[0]);
        return invoiceFor(rental, store.tool(rental.toolId));
      },
    },
    { method: "GET", path: "/overdue", run: () => overdueRentals(store, today()) },
    { method: "GET", path: "/reminders", run: () => pickupReminders(store, today()) },
  ];
}

export function createApp(
  data: DataFile,
  today: () => Date,
  log: Log = () => {},
): App {
  const routes = routesFor(Store.fromData(data), today);
  return {
    handle: (method, url, input = {}) => dispatch(routes, log, method, url, input),
  };
}
