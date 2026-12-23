import { readFile } from "node:fs/promises";
import { createServer } from "node:http";
import { extname, join, normalize } from "node:path";
import { launchChrome, openPage, PageError } from "./chrome.mjs";

const HARD_LIMIT_MS = 150_000;
const repo = process.argv[2];
const only = process.argv[3];
const failures = [];

const FIELDS = [
  ["name", "Full name", "input", "text"],
  ["email", "Email", "input", "email"],
  ["tour", "Tour", "select", ""],
  ["date", "Date", "input", "date"],
  ["adults", "Adults", "input", "number"],
  ["children", "Children", "input", "number"],
  ["lunch", "Packed lunch", "input", "checkbox"],
  ["note", "Message", "textarea", ""],
];
const VIEWS = ["form-view", "review", "done"];
const START = { name: "", email: "", tour: "", date: "", adults: "1", children: "0", lunch: false, note: "" };
const PRICES = { harbour: [1850, 900], island: [4200, 2100], sunset: [3500, 1750] };
const WEEKDAYS = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
const MONTHS = [
  "January", "February", "March", "April", "May", "June",
  "July", "August", "September", "October", "November", "December",
];

const NAME = "Enter your full name";
const EMAIL = "Enter a valid email address";
const TOUR = "Choose a tour";
const NO_DATE = "Choose a date";
const EARLY = "Choose a date from tomorrow on";
const FAR = "Choose a date within the next 90 days";
const ADULTS = "Enter 1 to 12 adults";
const CHILDREN = "Enter 0 to 11 children";
const CROWD = "A boat takes at most 12 people";
const NOTE = "Use at most 200 characters";

const TYPES = {
  ".html": "text/html; charset=utf-8",
  ".js": "text/javascript; charset=utf-8",
  ".mjs": "text/javascript; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".json": "application/json",
  ".svg": "image/svg+xml",
};

const server = createServer(async (request, response) => {
  const { pathname } = new URL(request.url, "http://localhost");
  const path = normalize(decodeURIComponent(pathname.endsWith("/") ? `${pathname}index.html` : pathname));
  try {
    const body = await readFile(join(repo, path));
    response.writeHead(200, { "content-type": TYPES[extname(path)] ?? "application/octet-stream" });
    response.end(body);
  } catch {
    response.writeHead(404);
    response.end();
  }
});

function dayIn(zone, offset = 0) {
  const parts = new Intl.DateTimeFormat("en-CA", { timeZone: zone, year: "numeric", month: "2-digit", day: "2-digit" });
  const [year, month, day] = parts.format(new Date()).split("-").map(Number);
  return new Date(Date.UTC(year, month - 1, day + offset)).toISOString().slice(0, 10);
}

function weekdayOf(day) {
  return new Date(`${day}T00:00:00Z`).getUTCDay();
}

function nextWeekday(zone, weekday) {
  for (let offset = 5; ; offset += 1) {
    const day = dayIn(zone, offset);
    if (weekdayOf(day) === weekday) {
      return day;
    }
  }
}

function longDate(day) {
  const [year, month, date] = day.split("-").map(Number);
  return `${WEEKDAYS[weekdayOf(day)]}, ${date} ${MONTHS[month - 1]} ${year}`;
}

function price({ tour, adults, children = 0, lunch = false, weekend = false }) {
  const [adult, child] = PRICES[tour];
  let cents = adults * (adult + (weekend ? 400 : 0)) + children * (child + (weekend ? 200 : 0));
  if (adults + children >= 8) {
    cents = Math.round(cents * 0.9);
  }
  return `€${((cents + (lunch ? 850 * (adults + children) : 0)) / 100).toFixed(2)}`;
}

const inPage = {
  shown: (id) => {
    const element = document.getElementById(id);
    if (!element || !element.checkVisibility({ visibilityProperty: true, opacityProperty: true })) {
      return false;
    }
    const box = element.getBoundingClientRect();
    return box.width > 1 && box.height > 1;
  },
  text: (id) => {
    if (!window.benchPlain) {
      window.benchPlain = new CSSStyleSheet();
      window.benchPlain.replaceSync("* { text-transform: none !important; }");
      document.adoptedStyleSheets = [...document.adoptedStyleSheets, window.benchPlain];
    }
    return document.getElementById(id)?.innerText.trim() ?? null;
  },
  values: (ids) =>
    Object.fromEntries(
      ids.map((id) => {
        const element = document.getElementById(id);
        return [id, element?.type === "checkbox" ? element.checked : (element?.value ?? null)];
      }),
    ),
  focused: () => document.activeElement?.id ?? "",
};

class Visitor {
  constructor(page, zone) {
    this.page = page;
    this.zone = zone;
  }

  async expect(what, read, wanted) {
    let last;
    const target = JSON.stringify(wanted);
    try {
      await this.page.until("", async () => {
        last = await read();
        return JSON.stringify(last) === target;
      }, 2000);
    } catch (error) {
      if (error instanceof PageError) {
        throw new PageError(`${what}: expected ${target}, found ${JSON.stringify(last)}`);
      }
      throw error;
    }
  }

  shown(id) {
    return this.page.run(inPage.shown, id);
  }

  async type(id, text) {
    const found = await this.page.run((wanted) => {
      const element = document.getElementById(wanted);
      element?.focus();
      element?.select?.();
      return Boolean(element);
    }, id);
    if (!found) {
      throw new PageError(`there is no #${id}`);
    }
    await this.page.press("Backspace");
    if (text !== "") {
      await this.page.send("Input.insertText", { text });
    }
  }

  async set(id, value) {
    const found = await this.page.run((wanted, next) => {
      const element = document.getElementById(wanted);
      if (!element) {
        return false;
      }
      element.focus();
      if (element.type === "checkbox") {
        if (element.checked !== next) {
          element.click();
        }
        return true;
      }
      element.value = next;
      element.dispatchEvent(new Event("input", { bubbles: true }));
      element.dispatchEvent(new Event("change", { bubbles: true }));
      return true;
    }, id, value);
    if (!found) {
      throw new PageError(`there is no #${id}`);
    }
  }

  async fill(entries) {
    for (const [id, value] of Object.entries(entries)) {
      if (id === "tour" || id === "date" || id === "lunch") {
        await this.set(id, value);
      } else {
        await this.type(id, value);
      }
    }
  }

  good(more = {}) {
    return { name: "Ann Lee", email: "ann@example.org", tour: "island", date: nextWeekday(this.zone, 3), ...more };
  }

  total(wanted, what) {
    return this.expect(`total ${what}`, () => this.page.run(inPage.text, "total"), wanted);
  }

  message(id, wanted, what = "") {
    return this.expect(
      `message of ${id}${what ? ` ${what}` : ""}`,
      async () => ((await this.shown(`${id}-error`)) ? this.page.run(inPage.text, `${id}-error`) : ""),
      wanted,
    );
  }

  async messages(wanted, what = "") {
    for (const [id] of FIELDS) {
      await this.message(id, wanted[id] ?? "", what);
    }
  }

  view(wanted, what = "") {
    return this.expect(
      `view on the screen${what ? ` ${what}` : ""}`,
      async () => {
        const all = [];
        for (const id of VIEWS) {
          if (await this.shown(id)) {
            all.push(id);
          }
        }
        return all;
      },
      [wanted],
    );
  }

  focus(wanted, what) {
    return this.expect(`focus ${what}`, () => this.page.run(inPage.focused), wanted);
  }

  values(wanted, what) {
    return this.expect(`fields ${what}`, () => this.page.run(inPage.values, Object.keys(wanted)), wanted);
  }

  text(id, wanted) {
    return this.expect(`text of ${id}`, () => this.page.run(inPage.text, id), wanted);
  }

  async review(entries) {
    await this.fill(entries);
    await this.page.click("continue");
    await this.view("review", "after Continue");
  }

  async tab(steps, watched) {
    const seen = [];
    for (let step = 0; step < steps; step += 1) {
      await this.page.press("Tab");
      const id = await this.page.run(inPage.focused);
      if (watched.includes(id) && !seen.includes(id)) {
        seen.push(id);
        await this.expect(
          `solid outline of 2 pixels on ${id} with the focus`,
          () =>
            this.page.run(() => {
              const style = getComputedStyle(document.activeElement);
              return style.outlineStyle === "solid" && Number.parseFloat(style.outlineWidth) >= 2;
            }),
          true,
        );
      }
      if (id === watched.at(-1)) {
        break;
      }
    }
    return seen;
  }

  fits(what) {
    return this.expect(
      `width at 360 pixels ${what}`,
      () =>
        this.page.run(() => {
          const wide = [];
          const root = document.documentElement;
          if (Math.max(root.scrollWidth, root.clientWidth) > 360) {
            wide.push(`page ${Math.max(root.scrollWidth, root.clientWidth)}`);
          }
          for (const element of document.querySelectorAll("[id]")) {
            const box = element.getBoundingClientRect();
            const typed = element.matches("input, textarea, select");
            const spills = !typed && element.clientWidth > 1 && element.scrollWidth > element.clientWidth + 1;
            if (element.checkVisibility() && box.width > 1 && (box.right > 361 || spills)) {
              wide.push(element.id);
            }
          }
          return wide;
        }),
      [],
    );
  }
}

const rules = [];
const rule = (name, body, options = {}) => rules.push({ name, body, options });

rule("the names of the fields for a screen reader", async ({ page }) => {
  const wrong = [];
  for (const [id, label, tag, type] of FIELDS) {
    const name = await page.nameOf(id).catch((error) => error.message);
    if (name !== label) {
      wrong.push(`${id} is read as ${JSON.stringify(name)}`);
    }
    const kind = await page.run((wanted) => {
      const element = document.getElementById(wanted);
      return element ? [element.localName, element.localName === "input" ? element.type : ""] : [];
    }, id);
    if (kind[0] !== tag || kind[1] !== type) {
      wrong.push(`${id} is ${kind.join(" ") || "missing"}`);
    }
    const visible = await page.run(inPage.text, "form-view");
    if (!visible?.includes(label)) {
      wrong.push(`the label ${label} is not visible`);
    }
  }
  if (wrong.length > 0) {
    throw new PageError(wrong.join(", "));
  }
});

rule("the page at the start", async (visitor) => {
  await visitor.view("form-view");
  await visitor.values(START, "at the start");
  await visitor.total("€0.00", "at the start");
  await visitor.messages({}, "at the start");
});

rule("the total is a polite live region", async ({ page }) => {
  const polite = await page.run(() => {
    const region = document.getElementById("total")?.closest("[aria-live], [role=status], output");
    return Boolean(region) && (region.getAttribute("aria-live") ?? "polite") === "polite";
  });
  if (!polite) {
    throw new PageError("total is not in a polite live region");
  }
});

rule("the total follows every field", async (visitor) => {
  await visitor.set("tour", "harbour");
  await visitor.total(price({ tour: "harbour", adults: 1 }), "after the tour");
  await visitor.type("adults", "3");
  await visitor.total(price({ tour: "harbour", adults: 3 }), "after typing adults");
  await visitor.type("children", "2");
  await visitor.total(price({ tour: "harbour", adults: 3, children: 2 }), "after typing children");
  await visitor.set("date", nextWeekday(visitor.zone, 0));
  await visitor.total(price({ tour: "harbour", adults: 3, children: 2, weekend: true }), "after choosing a Sunday");
  await visitor.set("tour", "sunset");
  await visitor.total(price({ tour: "sunset", adults: 3, children: 2, weekend: true }), "after another tour");
  await visitor.set("lunch", true);
  await visitor.total(price({ tour: "sunset", adults: 3, children: 2, weekend: true, lunch: true }), "after the lunch");
  await visitor.set("date", nextWeekday(visitor.zone, 3));
  await visitor.total(price({ tour: "sunset", adults: 3, children: 2, lunch: true }), "after choosing a Wednesday");
  await visitor.set("lunch", false);
  await visitor.total(price({ tour: "sunset", adults: 3, children: 2 }), "without the lunch");
  await visitor.set("tour", "");
  await visitor.total("€0.00", "without a tour");
});

rule("the total of a group", async (visitor) => {
  await visitor.fill({ tour: "island", adults: "5", children: "2" });
  await visitor.total(price({ tour: "island", adults: 5, children: 2 }), "for 7 people");
  await visitor.type("children", "3");
  await visitor.total(price({ tour: "island", adults: 5, children: 3 }), "for 5 adults and 3 children");
  await visitor.fill({ lunch: true, date: nextWeekday(visitor.zone, 6) });
  await visitor.total(
    price({ tour: "island", adults: 5, children: 3, lunch: true, weekend: true }),
    "for 8 people on a Saturday with lunch",
  );
  await visitor.set("date", dayIn(visitor.zone, -1 - ((weekdayOf(dayIn(visitor.zone)) + 0) % 7)));
  await visitor.total(
    price({ tour: "island", adults: 5, children: 3, lunch: true, weekend: true }),
    "for a Saturday in the past",
  );
});

rule("the total is zero while the numbers cannot be booked", async (visitor) => {
  await visitor.fill({ tour: "harbour", adults: "2" });
  for (const [adults, children] of [["", "0"], ["0", "2"], ["13", "0"], ["1.5", "0"], ["2", ""], ["2", "-1"], ["2", "12"], ["10", "3"]]) {
    await visitor.fill({ adults, children });
    await visitor.total("€0.00", `with adults "${adults}" and children "${children}"`);
    await visitor.fill({ adults: "2", children: "1" });
    await visitor.total(price({ tour: "harbour", adults: 2, children: 1 }), "with 2 adults and 1 child again");
  }
});

rule("the packed lunch depends on the tour", async (visitor) => {
  const lunch = (wanted, what) =>
    visitor.expect(
      `lunch [disabled, checked] ${what}`,
      () => visitor.page.run(() => ["disabled", "checked"].map((key) => document.getElementById("lunch")[key])),
      wanted,
    );
  await lunch([true, false], "without a tour");
  await visitor.set("tour", "island");
  await lunch([false, false], "on the island tour");
  await visitor.set("lunch", true);
  await visitor.set("tour", "sunset");
  await lunch([false, true], "after a change to the sunset tour");
  await visitor.set("tour", "harbour");
  await lunch([true, false], "on the harbour tour");
  await visitor.total(price({ tour: "harbour", adults: 1 }), "on the harbour tour after a lunch");
  await visitor.set("tour", "island");
  await lunch([false, false], "back on the island tour");
  await visitor.total(price({ tour: "island", adults: 1 }), "back on the island tour");
});

rule("no messages before the first Continue", async (visitor) => {
  await visitor.fill({ name: "A", email: "ann", adults: "0", children: "50", date: dayIn(visitor.zone, -3), note: "x".repeat(201) });
  await visitor.page.run(() => document.activeElement?.blur());
  await visitor.messages({}, "before Continue");
});

rule("Continue on an empty form", async (visitor) => {
  await visitor.page.click("continue");
  await visitor.messages({ name: NAME, email: EMAIL, tour: TOUR, date: NO_DATE }, "after Continue on the empty form");
  await visitor.focus("name", "after Continue on the empty form");
  await visitor.view("form-view", "after Continue with mistakes");
  await visitor.expect(
    "fields with aria-invalid and the message in aria-describedby",
    () =>
      visitor.page.run((ids) =>
        ids.filter((id) => {
          const field = document.getElementById(id);
          const described = (field.getAttribute("aria-describedby") ?? "").split(/\s+/);
          return field.getAttribute("aria-invalid") === "true" && described.includes(`${id}-error`);
        }), FIELDS.map(([id]) => id)),
    ["name", "email", "tour", "date"],
  );
  if (visitor.page.dialogs.length > 0) {
    throw new PageError(`a dialog opened: ${visitor.page.dialogs[0]}`);
  }
});

rule("messages follow while typing", async (visitor) => {
  await visitor.page.click("continue");
  await visitor.message("name", NAME);
  await visitor.type("name", " A ");
  await visitor.message("name", NAME, "with one letter");
  await visitor.type("name", "An");
  await visitor.message("name", "", "with two letters");
  await visitor.expect(
    "aria-invalid of a corrected field",
    () => visitor.page.run(() => document.getElementById("name").getAttribute("aria-invalid") === "true"),
    false,
  );
  await visitor.message("email", EMAIL, "after correcting the name");
  await visitor.type("name", "");
  await visitor.message("name", NAME, "after emptying it again");
  await visitor.set("tour", "sunset");
  await visitor.message("tour", "", "after choosing one");
  await visitor.type("adults", "0");
  await visitor.message("adults", ADULTS, "typed after Continue");
  await visitor.type("note", "x".repeat(201));
  await visitor.message("note", NOTE, "typed after Continue");
  await visitor.type("note", "x".repeat(200));
  await visitor.message("note", "", "with 200 characters");
});

rule("the rule for the email address", async (visitor) => {
  await visitor.page.click("continue");
  for (const wrong of ["ann", "ann@example", "a@b@example.org", "@example.org", "ann@", "an n@example.org", "ann@.org", "ann@example."]) {
    await visitor.type("email", "ann@example.org");
    await visitor.message("email", "", "with ann@example.org");
    await visitor.type("email", wrong);
    await visitor.message("email", EMAIL, `with ${wrong}`);
  }
  await visitor.type("email", "a.b+c@mail.example.co.uk");
  await visitor.message("email", "", "with a.b+c@mail.example.co.uk");
});

rule("the rule for the date", async (visitor) => {
  await visitor.page.click("continue");
  for (const [offset, wanted] of [[1, ""], [0, EARLY], [90, ""], [91, FAR], [-1, EARLY], [400, FAR], [30, ""]]) {
    await visitor.set("date", dayIn(visitor.zone, offset));
    await visitor.message("date", wanted, `${offset} days from today`);
  }
  await visitor.set("date", "");
  await visitor.message("date", NO_DATE, "when it is emptied");
});

rule("the rules for adults and children", async (visitor) => {
  await visitor.page.click("continue");
  for (const [adults, children, first, second] of [
    ["", "0", ADULTS, ""],
    ["13", "0", ADULTS, ""],
    ["1.5", "0", ADULTS, ""],
    ["-2", "0", ADULTS, ""],
    ["12", "0", "", ""],
    ["1", "", "", CHILDREN],
    ["1", "12", "", CHILDREN],
    ["1", "-1", "", CHILDREN],
    ["1", "2.5", "", CHILDREN],
    ["1", "11", "", ""],
    ["0", "12", ADULTS, CHILDREN],
    ["10", "3", "", CROWD],
    ["9", "3", "", ""],
  ]) {
    await visitor.fill({ children, adults });
    await visitor.message("adults", first, `with "${adults}" and "${children}"`);
    await visitor.message("children", second, `with "${adults}" and "${children}"`);
  }
  await visitor.type("adults", "11");
  await visitor.message("children", CROWD, "after one more adult");
  await visitor.type("adults", "13");
  await visitor.message("children", "", "after 13 adults");
});

rule("Continue goes to the first wrong field", async (visitor) => {
  await visitor.fill(visitor.good({ children: "20", note: "x".repeat(250) }));
  await visitor.page.click("continue");
  await visitor.messages({ children: CHILDREN, note: NOTE }, "with two mistakes");
  await visitor.focus("children", "on the first mistake");
  await visitor.type("children", "0");
  await visitor.page.click("continue");
  await visitor.focus("note", "on the only mistake");
  await visitor.values({ note: "x".repeat(250) }, "with a long message");
  await visitor.type("note", "");
  await visitor.page.click("continue");
  await visitor.view("review", "after correcting everything");
});

rule("the summary", async (visitor) => {
  const day = nextWeekday(visitor.zone, 6);
  await visitor.review(
    visitor.good({
      name: "  Ann <b>Lee</b> &amp; Co ",
      date: day,
      adults: "2",
      children: "1",
      lunch: true,
      note: "\n Window <i>seat</i>\nplease \n",
    }),
  );
  await visitor.focus("review-title", "after opening the summary");
  await visitor.text("review-title", "Check your booking");
  await visitor.text("review-name", "Ann <b>Lee</b> &amp; Co");
  await visitor.text("review-email", "ann@example.org");
  await visitor.text("review-tour", "Island tour");
  await visitor.text("review-date", longDate(day));
  await visitor.text("review-people", "2 adults, 1 child");
  await visitor.text("review-lunch", "Yes");
  await visitor.text("review-note", "Window <i>seat</i>\nplease");
  await visitor.text("review-total", price({ tour: "island", adults: 2, children: 1, lunch: true, weekend: true }));
  await visitor.text("back", "Back");
  await visitor.text("book", "Book now");
});

rule("the summary without extras", async (visitor) => {
  await visitor.review(visitor.good({ tour: "harbour" }));
  await visitor.text("review-tour", "Harbour tour");
  await visitor.text("review-people", "1 adult");
  await visitor.text("review-lunch", "No");
  await visitor.text("review-note", "None");
  await visitor.page.click("back");
  await visitor.view("form-view", "after Back");
  await visitor.fill({ adults: "3", children: "4", note: "  \n " });
  await visitor.page.click("continue");
  await visitor.view("review", "after the second Continue");
  await visitor.text("review-people", "3 adults, 4 children");
  await visitor.text("review-note", "None");
  await visitor.text("review-total", price({ tour: "harbour", adults: 3, children: 4 }));
});

const TYPED = { name: " Ann Lee ", tour: "sunset", adults: "4", children: "5", lunch: true, note: "first line\nsecond line " };

rule("Back keeps everything", async (visitor) => {
  const entries = visitor.good(TYPED);
  await visitor.review(entries);
  await visitor.page.click("back");
  await visitor.view("form-view", "after Back");
  await visitor.values(entries, "after Back");
  await visitor.total(price({ tour: "sunset", adults: 4, children: 5, lunch: true }), "after Back");
  await visitor.focus("name", "after Back");
  await visitor.messages({}, "after Back");
  for (let round = 0; round < 2; round += 1) {
    await visitor.page.click("continue");
    await visitor.view("review", "after Continue again");
    await visitor.focus("review-title", "after Continue again");
    await visitor.page.click("back");
    await visitor.view("form-view", "after Back again");
  }
  await visitor.values(entries, "after going back three times");
});

rule("the Back button of the browser", async (visitor) => {
  const entries = visitor.good(TYPED);
  await visitor.review(entries);
  for (let round = 0; round < 2; round += 1) {
    await visitor.page.run(() => setTimeout(() => history.back(), 0) && null);
    await visitor.view("form-view", "after the Back button of the browser");
    await visitor.values(entries, "after the Back button of the browser");
    await visitor.focus("name", "after the Back button of the browser");
    await visitor.page.click("continue");
    await visitor.view("review", "after Continue again");
  }
  await visitor.page.click("back");
  await visitor.view("form-view", "after Back");
  await visitor.page.click("continue");
  await visitor.view("review", "after the last Continue");
  await visitor.page.run(() => setTimeout(() => history.back(), 0) && null);
  await visitor.view("form-view", "after the Back button of the browser, later");
  await visitor.values(entries, "after the Back button of the browser, later");
});

rule("booking and a new booking", async (visitor) => {
  await visitor.review(visitor.good({ name: " Ann <b>Lee</b>", lunch: true, adults: "2", note: "Hello" }));
  await visitor.page.click("book");
  await visitor.view("done", "after Book now");
  await visitor.focus("done-title", "after Book now");
  await visitor.text("done-title", "Thank you, Ann <b>Lee</b>!");
  await visitor.text("done-text", "We will write to ann@example.org.");
  await visitor.text("new", "New booking");
  await visitor.page.click("new");
  await visitor.view("form-view", "after New booking");
  await visitor.values(START, "after New booking");
  await visitor.total("€0.00", "after New booking");
  await visitor.focus("name", "after New booking");
  await visitor.expect("lunch is disabled after New booking", () => visitor.page.run(() => document.getElementById("lunch").disabled), true);
  await visitor.type("name", "A");
  await visitor.set("tour", "island");
  await visitor.set("tour", "");
  await visitor.messages({}, "after New booking");
  await visitor.page.click("continue");
  await visitor.message("name", NAME, "after Continue in the new booking");
  await visitor.fill(visitor.good({ name: "Bob Ray", email: "bob@example.org" }));
  await visitor.page.click("continue");
  await visitor.view("review", "of the second booking");
  await visitor.text("review-name", "Bob Ray");
  await visitor.text("review-people", "1 adult");
  await visitor.page.click("book");
  await visitor.text("done-title", "Thank you, Bob Ray!");
});

rule("Tab goes through the form in order", async (visitor) => {
  const order = [...FIELDS.map(([id]) => id), "continue"];
  await visitor.page.run(() => {
    document.body.tabIndex = -1;
    document.body.focus();
    document.body.removeAttribute("tabindex");
  });
  const first = await visitor.tab(24, order);
  const plain = order.filter((id) => id !== "lunch");
  if (first.join() !== plain.join()) {
    throw new PageError(`without a tour Tab goes to ${first.join(", ")}`);
  }
  await visitor.set("tour", "island");
  await visitor.page.run(() => document.getElementById("name").focus());
  const second = ["name", ...(await visitor.tab(24, order))];
  if (second.join() !== order.join()) {
    throw new PageError(`with the island tour Tab goes to ${second.join(", ")}`);
  }
});

rule("booking without a mouse", async (visitor) => {
  const { page } = visitor;
  await visitor.fill(visitor.good());
  await page.run(() => document.getElementById("note").focus());
  await visitor.tab(3, ["continue"]);
  await visitor.focus("continue", "after Tab from Message");
  await page.press(" ");
  await visitor.view("review", "after Space on Continue");
  await visitor.focus("review-title", "after Space on Continue");
  const buttons = await visitor.tab(4, ["back", "book"]);
  if (buttons.join() !== "back,book") {
    throw new PageError(`in the summary Tab goes to ${buttons.join(", ") || "neither button"}`);
  }
  await page.run(() => document.getElementById("back").focus());
  await page.press("Enter");
  await visitor.view("form-view", "after Enter on Back");
  await page.run(() => document.getElementById("continue").focus());
  await page.press("Enter");
  await visitor.view("review", "after Enter on Continue");
  await page.run(() => document.getElementById("back").focus());
  await page.press(" ");
  await visitor.view("form-view", "after Space on Back");
  await page.run(() => document.getElementById("email").focus());
  await page.press("Enter");
  await visitor.view("review", "after Enter in Email");
  await visitor.tab(4, ["back", "book"]);
  await page.press(" ");
  await visitor.view("done", "after Space on Book now");
  const last = await visitor.tab(3, ["new"]);
  if (last.join() !== "new") {
    throw new PageError("after booking Tab does not reach New booking");
  }
  await page.press("Enter");
  await visitor.view("form-view", "after Enter on New booking");
  await visitor.focus("name", "after Enter on New booking");
  await page.press("Enter");
  await visitor.message("name", NAME, "after Enter in Full name");
  await visitor.focus("name", "after Enter in Full name");
});

rule("a phone 360 pixels wide", async (visitor) => {
  const word = "Donaudampfschifffahrtsgesellschaftskapitaen".repeat(3);
  await visitor.fits("at the start");
  await visitor.fill({ adults: "0", children: "40", note: "x".repeat(201) });
  await visitor.page.click("continue");
  await visitor.message("note", NOTE);
  await visitor.fits("with all messages");
  await visitor.fill(visitor.good({ name: word, email: `${word}@example.org`, adults: "2", children: "1", note: "x".repeat(200) }));
  await visitor.page.click("continue");
  await visitor.view("review", "after Continue");
  await visitor.fits("in the summary");
  await visitor.page.click("book");
  await visitor.view("done", "after Book now");
  await visitor.fits("in the thanks");
}, { width: 360 });

for (const zone of ["Pacific/Kiritimati", "Pacific/Pago_Pago"]) {
  rule(`today is the day of the visitor (${zone})`, async (visitor) => {
    await visitor.page.click("continue");
    await visitor.set("date", dayIn(zone, 0));
    await visitor.message("date", EARLY, "today");
    await visitor.set("date", dayIn(zone, 1));
    await visitor.message("date", "", "tomorrow");
    await visitor.set("date", dayIn(zone, 90));
    await visitor.message("date", "", "in 90 days");
    await visitor.set("date", dayIn(zone, 91));
    await visitor.message("date", FAR, "in 91 days");
  }, { zone });

  rule(`the day of the week does not depend on the time zone (${zone})`, async (visitor) => {
    const saturday = nextWeekday(zone, 6);
    await visitor.fill(visitor.good({ date: nextWeekday(zone, 1) }));
    await visitor.total(price({ tour: "island", adults: 1 }), "on a Monday");
    await visitor.set("date", saturday);
    await visitor.total(price({ tour: "island", adults: 1, weekend: true }), "on a Saturday");
    await visitor.page.click("continue");
    await visitor.text("review-date", longDate(saturday));
  }, { zone });
}

function breakOff(error) {
  console.log(`the check broke: ${error?.message ?? error}`);
  process.exit(1);
}

process.on("uncaughtException", breakOff);
process.on("unhandledRejection", breakOff);

const chrome = launchChrome();
process.on("exit", chrome.killNow);
for (const signal of ["SIGINT", "SIGTERM", "SIGHUP"]) {
  process.on(signal, () => process.exit(1));
}
setTimeout(() => {
  console.log("the page was not checked to the end: out of time");
  process.exit(1);
}, HARD_LIMIT_MS).unref();

async function attempt({ body, options }, url) {
  const zone = options.zone ?? "UTC";
  const page = await openPage(chrome, url, { ...options, zone });
  try {
    await body(new Visitor(page, zone));
  } finally {
    await page.close();
  }
}

await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve));
const url = `http://127.0.0.1:${server.address().port}/`;

for (const entry of rules) {
  if (only && !entry.name.includes(only)) {
    continue;
  }
  const zone = entry.options.zone ?? "UTC";
  const before = dayIn(zone);
  try {
    await attempt(entry, url).catch((error) => {
      if (dayIn(zone) === before) {
        throw error;
      }
      return attempt(entry, url);
    });
  } catch (error) {
    if (!(error instanceof PageError)) {
      throw error;
    }
    failures.push(entry.name);
    console.log(`${entry.name}: ${error.message}`.slice(0, 300));
  }
}

await chrome.close();
server.close();
server.closeAllConnections();
process.exit(failures.length > 0 ? 1 : 0);
