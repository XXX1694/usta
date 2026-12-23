import assert from "node:assert/strict";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

const repo = process.argv[2];
const { createApp } = await import(pathToFileURL(join(repo, "src/app.ts")).href);

const failures = [];

function rule(name, body) {
  try {
    body();
  } catch (error) {
    const text = String(error?.message ?? error).split("\n").filter(Boolean).slice(0, 6).join(" ");
    failures.push(`${name}: ${text.slice(0, 220)}`);
  }
}

function data() {
  return {
    tools: [
      { id: "saw-3", name: "Table saw", dayCents: 2400 },
      { id: "mixer-1", name: "Concrete mixer", dayCents: 3150 },
      { id: "drill-7", name: "Hammer drill", dayCents: 1290 },
      { id: "ladder-2", name: "Ladder 6 m", dayCents: 850 },
    ],
    rentals: [
      { id: "r-101", tool: "mixer-1", customer: "Bauhof Nord", from: "2026-04-27", to: "2026-05-02", returnedOn: "2026-05-05", extras: [{ text: "cleaning", cents: 2500 }] },
      { id: "r-102", tool: "saw-3", customer: "Lena Hofer", from: "2026-05-08", to: "2026-05-12" },
      { id: "r-103", tool: "drill-7", customer: "Emil Brandt", from: "2026-05-04", to: "2026-05-06" },
      { id: "r-104", tool: "ladder-2", customer: "Malerei Kunz", from: "2026-05-01", to: "2026-05-09" },
      { id: "r-105", tool: "mixer-1", customer: "Ida Sommer", from: "2026-05-12", to: "2026-05-13" },
      { id: "r-106", tool: "saw-3", customer: "Tischlerei Wolf", from: "2026-05-01", to: "2026-05-06", returnedOn: "2026-05-05" },
      { id: "r-107", tool: "saw-3", customer: "Jonas Pichler", from: "2026-05-14", to: "2026-05-16" },
      { id: "r-108", tool: "drill-7", customer: "Bauhof Nord", from: "2026-05-12", to: "2026-05-20" },
      { id: "r-109", tool: "ladder-2", customer: "Rosa Lind", from: "2026-04-01", to: "2026-04-02", returnedOn: "2026-04-03" },
    ],
  };
}

function open(day = "2026-05-11", source = data()) {
  const app = createApp(source, () => new Date(`${day}T00:00:00Z`), () => {});
  return (method, url, input) => JSON.parse(JSON.stringify(app.handle(method, url, input)));
}

const RENTALS = data().rentals.map((rental) => rental.id);
const PAGES = [
  "/tools",
  ...data().tools.flatMap((tool) => [`/calendar/${tool.id}?month=2026-05`, `/calendar/${tool.id}?month=2026-04`]),
  "/rentals",
  ...RENTALS.flatMap((id) => [`/rentals/${id}`, `/rentals/${id}/invoice`]),
  "/overdue",
  "/reminders",
];

const readAll = (ask, pages = PAGES) => Object.fromEntries(pages.map((page) => [page, ask("GET", page)]));
const fresh = (day) => Object.fromEntries(PAGES.map((page) => [page, open(day)("GET", page)]));

function requireSame(actual, expected, when) {
  for (const page of PAGES) {
    assert.equal(JSON.stringify(actual[page]), JSON.stringify(expected[page]), `GET ${page} answers something else ${when}`);
  }
}

function busyDays(answer, id) {
  assert.equal(answer.status, 200, `the calendar answers ${answer.status} ${JSON.stringify(answer.body.error)}`);
  return answer.body.days.filter((entry) => entry.rental === id).map((entry) => entry.day.slice(8)).join(" ");
}

rule("the calendar after a day of work", () => {
  const ask = open();
  for (const page of ["/tools", "/overdue", "/reminders", "/overdue", "/rentals", "/reminders"]) {
    ask("GET", page);
  }
  ask("POST", "/rentals/r-102/extend", { days: 2 });
  const calendar = ask("GET", "/calendar/saw-3?month=2026-05");
  assert.equal(busyDays(calendar, "r-102"), "08 09 10 11 12");
  assert.equal(busyDays(calendar, "r-107"), "14 15 16");
  assert.equal(busyDays(calendar, "r-106"), "01 02 03 04 05");
  assert.equal(busyDays(calendar, null), "06 07 13 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31");
});

for (const page of PAGES) {
  rule(`GET ${page} changes nothing`, () => {
    for (const day of ["2026-05-11", "2026-05-13"]) {
      const ask = open(day);
      ask("GET", page);
      ask("GET", page);
      requireSame(readAll(ask), fresh(day), `after GET ${page}`);
    }
  });
}

rule("pages in the other order", () => {
  const ask = open();
  requireSame(readAll(ask, [...PAGES].reverse()), fresh(), "when the pages are read in the other order");
  requireSame(readAll(ask), fresh(), "in the second round");
});

const REFUSED = [
  ["/rentals/r-102/extend", { days: 2 }, 409],
  ["/rentals/r-105/extend", { days: 0 }, 400],
  ["/rentals/r-106/extend", { days: 3 }, 409],
  ["/rentals/r-101/return", { on: "2026-05-06" }, 409],
  ["/rentals/r-102/return", { on: "2026-05-01" }, 400],
  ["/rentals/r-102/extras", { text: "blade", cents: 1.5 }, 400],
  ["/rentals", { tool: "saw-3", customer: "A", from: "2026-05-13", to: "2026-05-15" }, 409],
  ["/rentals", { tool: "saw-3", customer: "A", from: "2026-05-20", to: "2026-05-19" }, 400],
  ["/rentals/r-999/extend", { days: 1 }, 404],
];

for (const [url, input, status] of REFUSED) {
  rule(`a refused POST ${url} ${JSON.stringify(input)} changes nothing`, () => {
    const ask = open();
    assert.equal(ask("POST", url, input).status, status);
    assert.equal(ask("POST", url, input).status, status);
    requireSame(readAll(ask), fresh(), "after the refused request");
  });
}

rule("a refused extension names the first taken day, every time", () => {
  const ask = open();
  for (let round = 0; round < 3; round += 1) {
    assert.deepEqual(ask("POST", "/rentals/r-102/extend", { days: 4 }), {
      status: 409,
      body: { error: "saw-3 is taken on 2026-05-14" },
    });
  }
});

rule("an extension moves the last day exactly once", () => {
  const ask = open();
  ask("GET", "/overdue");
  assert.equal(ask("POST", "/rentals/r-102/extend", { days: 1 }).body.to, "2026-05-13");
  ask("GET", "/overdue");
  ask("GET", "/reminders");
  assert.equal(ask("GET", "/rentals/r-102").body.to, "2026-05-13");
  assert.equal(ask("GET", "/rentals/r-102/invoice").body.totalCents, 6 * 2400);
  assert.equal(busyDays(ask("GET", "/calendar/saw-3?month=2026-05"), "r-102"), "08 09 10 11 12 13");
});

rule("a free day can be booked after the lists were opened", () => {
  const ask = open();
  ask("GET", "/overdue");
  ask("GET", "/reminders");
  const answer = ask("POST", "/rentals", { tool: "saw-3", customer: "Rosa Lind", from: "2026-05-13", to: "2026-05-13" });
  assert.equal(answer.status, 201);
  const id = answer.body.id;
  ask("GET", "/overdue");
  ask("GET", "/reminders");
  const { from, to } = ask("GET", `/rentals/${id}`).body;
  assert.deepEqual([from, to], ["2026-05-13", "2026-05-13"]);
});

rule("a late return is billed once, after the extras", () => {
  const ask = open();
  ask("GET", "/overdue");
  assert.equal(ask("POST", "/rentals/r-104/return", { on: "2026-05-11" }).status, 200);
  ask("GET", "/rentals/r-104/invoice");
  assert.equal(ask("POST", "/rentals/r-104/extras", { text: "new rung", cents: 1900 }).status, 200);
  for (let round = 0; round < 3; round += 1) {
    assert.deepEqual(ask("GET", "/rentals/r-104/invoice").body, {
      rental: "r-104",
      customer: "Malerei Kunz",
      lines: [
        { text: "Ladder 6 m, 9 days from 2026-05-01", cents: 7650 },
        { text: "new rung", cents: 1900 },
        { text: "late return, 2 days", cents: 2550 },
      ],
      totalCents: 12100,
    });
  }
  assert.deepEqual(ask("GET", "/rentals/r-104").body.extras, [{ text: "new rung", cents: 1900 }]);
});

rule("the overdue list from day to day", () => {
  let day = "2026-05-08";
  const app = createApp(data(), () => new Date(`${day}T00:00:00Z`), () => {});
  const lists = {};
  for (day of ["2026-05-08", "2026-05-09", "2026-05-11", "2026-05-12", "2026-05-15"]) {
    lists[day] = app.handle("GET", "/overdue").body.map((entry) => `${entry.rental}:${entry.daysLate}`).join(" ");
  }
  assert.deepEqual(lists, {
    "2026-05-08": "",
    "2026-05-09": "r-103:3",
    "2026-05-11": "r-103:5",
    "2026-05-12": "r-104:3 r-103:6",
    "2026-05-15": "r-104:6 r-103:9 r-102:3",
  });
});

rule("the reminders from day to day", () => {
  let day = "2026-05-10";
  const app = createApp(data(), () => new Date(`${day}T00:00:00Z`), () => {});
  const texts = {};
  for (day of ["2026-05-10", "2026-05-11", "2026-05-12", "2026-05-13"]) {
    texts[day] = app.handle("GET", "/reminders").body.map((entry) => `${entry.rental} ${entry.text}`);
  }
  assert.deepEqual(texts, {
    "2026-05-10": [],
    "2026-05-11": [
      "r-105 Concrete mixer is ready for you on 2026-05-12",
      "r-108 Hammer drill is ready for you on 2026-05-12",
    ],
    "2026-05-12": [],
    "2026-05-13": ["r-107 Table saw is ready for you on 2026-05-14"],
  });
});

rule("a data file with a double booking is reported by the calendar", () => {
  const source = data();
  source.rentals[1].to = "2026-05-15";
  const ask = open("2026-05-11", source);
  const expected = { status: 500, body: { error: "saw-3 is booked twice on 2026-05-14: r-102 and r-107" } };
  assert.deepEqual(ask("GET", "/calendar/saw-3?month=2026-05"), expected);
  assert.deepEqual(ask("GET", "/calendar/saw-3?month=2026-05"), expected);
  assert.equal(ask("GET", "/calendar/saw-3?month=2026-04").status, 200);
  assert.equal(ask("GET", "/calendar/drill-7?month=2026-05").status, 200);
});

for (const failure of failures) {
  console.log(failure);
}
process.exit(failures.length > 0 ? 1 : 0);
