import { badRequest } from "./errors.ts";

const DAY_MS = 24 * 60 * 60 * 1000;

export function parseDay(text: unknown): Date {
  if (typeof text !== "string" || !/^\d{4}-\d{2}-\d{2}$/.test(text)) {
    throw badRequest(`not a day: ${text}`);
  }
  const day = new Date(`${text}T00:00:00Z`);
  if (Number.isNaN(day.getTime()) || formatDay(day) !== text) {
    throw badRequest(`not a day: ${text}`);
  }
  return day;
}

export function formatDay(day: Date): string {
  return day.toISOString().slice(0, 10);
}

export function shiftDays(day: Date, count: number): Date {
  day.setUTCDate(day.getUTCDate() + count);
  return day;
}

export function daysFromTo(first: Date, last: Date): number {
  return Math.round((last.getTime() - first.getTime()) / DAY_MS);
}

export function monthRange(month: string | null): { first: Date; last: Date } {
  if (month === null || !/^\d{4}-(0[1-9]|1[0-2])$/.test(month)) {
    throw badRequest(`not a month: ${month}`);
  }
  const first = parseDay(`${month}-01`);
  const last = new Date(Date.UTC(first.getUTCFullYear(), first.getUTCMonth() + 1, 0));
  return { first, last };
}
