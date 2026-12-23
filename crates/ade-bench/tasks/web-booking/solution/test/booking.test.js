import assert from "node:assert/strict";
import { test } from "node:test";
import {
  dateError,
  findErrors,
  formatDay,
  formatPeople,
  isEmail,
  peopleErrors,
  totalCents,
} from "../rules.js";

const WEDNESDAY = "2026-05-13";
const SATURDAY = "2026-05-16";

test("the weekend costs more, children half of it", () => {
  const booking = { tour: "island", adults: "2", children: "1", lunch: false };
  assert.equal(totalCents({ ...booking, date: WEDNESDAY }), 10500);
  assert.equal(totalCents({ ...booking, date: SATURDAY }), 11500);
});

test("children count for the group and for the lunch, the lunch gets no discount", () => {
  const booking = { tour: "sunset", date: WEDNESDAY, adults: "5", children: "3", lunch: true };
  assert.equal(totalCents(booking), 22750 - 2275 + 6800);
});

test("there is no total for numbers that cannot be booked", () => {
  const booking = { tour: "sunset", date: WEDNESDAY, lunch: false };
  for (const [adults, children] of [["", "0"], ["0", "1"], ["1.5", "0"], ["1", ""], ["10", "3"]]) {
    assert.equal(totalCents({ ...booking, adults, children }), 0);
  }
});

test("adults and children are checked together", () => {
  const crowd = "A boat takes at most 12 people";
  assert.deepEqual(peopleErrors("10", "3"), { adults: "", children: crowd });
  assert.deepEqual(peopleErrors("13", "3"), { adults: "Enter 1 to 12 adults", children: "" });
  assert.deepEqual(peopleErrors("1", "12"), { adults: "", children: "Enter 0 to 11 children" });
});

test("dates from tomorrow to the 90th day can be booked", () => {
  assert.equal(dateError("", "2026-02-10"), "Choose a date");
  assert.equal(dateError("2026-02-10", "2026-02-10"), "Choose a date from tomorrow on");
  assert.equal(dateError("2026-02-11", "2026-02-10"), "");
  assert.equal(dateError("2026-05-11", "2026-02-10"), "");
  assert.equal(dateError("2026-05-12", "2026-02-10"), "Choose a date within the next 90 days");
});

test("an address has one at sign and a dot in the middle of the domain", () => {
  assert.equal(isEmail("a.b@mail.example.org"), true);
  for (const wrong of ["ann@example", "a@b@example.org", "ann@.org", "ann@example.", "a n@example.org"]) {
    assert.equal(isEmail(wrong), false, wrong);
  }
});

test("texts of the summary", () => {
  assert.equal(formatDay("2026-05-09"), "Saturday, 9 May 2026");
  assert.equal(formatPeople(1, 0), "1 adult");
  assert.equal(formatPeople(2, 1), "2 adults, 1 child");
});

test("a complete booking has no mistakes", () => {
  const booking = {
    name: "Ann Lee",
    email: "ann@example.org",
    tour: "island",
    date: SATURDAY,
    adults: "2",
    children: "0",
    lunch: true,
    note: "x".repeat(200),
  };
  assert.deepEqual(Object.values(findErrors(booking, WEDNESDAY)).filter(Boolean), []);
  assert.equal(findErrors({ ...booking, note: "x".repeat(201) }, WEDNESDAY).note, "Use at most 200 characters");
});
