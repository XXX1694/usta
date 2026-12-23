import { firstTakenDay } from "./availability.ts";
import { parseDay, shiftDays } from "./days.ts";
import { badRequest, conflict } from "./errors.ts";
import type { Store } from "./store.ts";
import type { Rental } from "./types.ts";

export type Input = Record<string, unknown>;

function requireText(value: unknown, field: string): string {
  if (typeof value !== "string" || value.trim() === "") {
    throw badRequest(`${field} is missing`);
  }
  return value.trim();
}

function requireFree(
  store: Store,
  toolId: string,
  from: Date,
  to: Date,
  exceptId?: string,
): void {
  const taken = firstTakenDay(store, toolId, from, to, exceptId);
  if (taken) {
    throw conflict(`${toolId} is taken on ${taken}`);
  }
}

export function book(store: Store, input: Input): Rental {
  const tool = store.tool(requireText(input.tool, "tool"));
  const customer = requireText(input.customer, "customer");
  const from = parseDay(input.from);
  const to = parseDay(input.to);
  if (to < from) {
    throw badRequest("a rental cannot end before it begins");
  }
  requireFree(store, tool.id, from, to);
  const rental = { id: store.nextRentalId(), toolId: tool.id, customer, from, to, extras: [] };
  store.save(rental);
  return store.rental(rental.id);
}

export function extend(store: Store, id: string, input: Input): Rental {
  const rental = store.rental(id);
  const days = input.days;
  if (typeof days !== "number" || !Number.isInteger(days) || days < 1) {
    throw badRequest("days must be a whole number from 1");
  }
  if (rental.returnedOn) {
    throw conflict(`${id} has been returned`);
  }
  const until = shiftDays(rental.to, days);
  requireFree(store, rental.toolId, rental.from, until, id);
  store.save({ ...rental, to: until });
  return store.rental(id);
}

export function giveBack(store: Store, id: string, input: Input): Rental {
  const rental = store.rental(id);
  const returnedOn = parseDay(input.on);
  if (rental.returnedOn) {
    throw conflict(`${id} has been returned`);
  }
  if (returnedOn < rental.from) {
    throw badRequest("a tool cannot come back before it was picked up");
  }
  store.save({ ...rental, returnedOn });
  return store.rental(id);
}

export function addExtra(store: Store, id: string, input: Input): Rental {
  const rental = store.rental(id);
  const text = requireText(input.text, "text");
  const cents = input.cents;
  if (typeof cents !== "number" || !Number.isInteger(cents) || cents < 0) {
    throw badRequest("cents must be a whole number from 0");
  }
  store.save({ ...rental, extras: [...rental.extras, { text, cents }] });
  return store.rental(id);
}
