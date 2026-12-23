import assert from "node:assert/strict";
import { test } from "node:test";
import type { Calendar } from "../src/calendar.ts";
import { openShop } from "./helpers.ts";

test("the calendar shows who has the tool", () => {
  const calendar = openShop().handle("GET", "/calendar/saw-3?month=2026-05").body as Calendar;
  assert.equal(calendar.days.length, 31);
  const busy = calendar.days.filter((entry) => entry.rental).map((entry) => entry.day.slice(8));
  assert.deepEqual(busy, ["01", "02", "03", "04", "05", "08", "09", "10", "11", "12", "14", "15", "16"]);
});

test("the list of tools says when they are free", () => {
  const tools = openShop().handle("GET", "/tools").body as { id: string; nextFree: string }[];
  assert.deepEqual(
    tools.map((tool) => [tool.id, tool.nextFree]),
    [
      ["saw-3", "2026-05-13"],
      ["mixer-1", "2026-05-11"],
      ["drill-7", "2026-05-11"],
      ["ladder-2", "2026-05-11"],
    ],
  );
});

test("a late return costs one and a half times the daily price", () => {
  assert.deepEqual(openShop().handle("GET", "/rentals/r-101/invoice").body, {
    rental: "r-101",
    customer: "Bauhof Nord",
    lines: [
      { text: "Concrete mixer, 6 days from 2026-04-27", cents: 18900 },
      { text: "cleaning", cents: 2500 },
      { text: "late return, 3 days", cents: 14175 },
    ],
    totalCents: 35575,
  });
});

test("an early return is billed as booked", () => {
  const invoice = openShop().handle("GET", "/rentals/r-106/invoice").body as { totalCents: number };
  assert.equal(invoice.totalCents, 6 * 2400);
});

test("a tool that is missing for more than two days is overdue", () => {
  assert.deepEqual(openShop("2026-05-12").handle("GET", "/overdue").body, [
    { rental: "r-104", customer: "Malerei Kunz", tool: "Ladder 6 m", daysLate: 3 },
    { rental: "r-103", customer: "Emil Brandt", tool: "Hammer drill", daysLate: 6 },
  ]);
});

test("customers are reminded on the day before", () => {
  assert.deepEqual(openShop("2026-05-13").handle("GET", "/reminders").body, [
    { rental: "r-107", customer: "Jonas Pichler", text: "Table saw is ready for you on 2026-05-14" },
  ]);
});
