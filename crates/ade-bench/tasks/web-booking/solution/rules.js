export const TOURS = {
  harbour: { name: "Harbour tour", adultCents: 1850, childCents: 900, lunch: false },
  island: { name: "Island tour", adultCents: 4200, childCents: 2100, lunch: true },
  sunset: { name: "Sunset tour", adultCents: 3500, childCents: 1750, lunch: true },
};

export const LUNCH_CENTS = 850;
export const WEEKEND_ADULT_CENTS = 400;
export const WEEKEND_CHILD_CENTS = 200;
export const GROUP_SIZE = 8;
export const GROUP_PERCENT = 10;
export const MOST_PEOPLE = 12;
export const MOST_CHILDREN = 11;
export const MOST_DAYS_AHEAD = 90;
export const MOST_NOTE_CHARACTERS = 200;

const DAY_MS = 24 * 60 * 60 * 1000;

export function formatEuro(cents) {
  return `€${(cents / 100).toFixed(2)}`;
}

function utcTime(day) {
  const [year, month, date] = day.split("-").map(Number);
  return Date.UTC(year, month - 1, date);
}

export function localDay(moment) {
  const month = String(moment.getMonth() + 1).padStart(2, "0");
  const date = String(moment.getDate()).padStart(2, "0");
  return `${moment.getFullYear()}-${month}-${date}`;
}

export function isWeekend(day) {
  return Boolean(day) && [0, 6].includes(new Date(utcTime(day)).getUTCDay());
}

export function formatDay(day) {
  const parts = new Intl.DateTimeFormat("en-GB", {
    timeZone: "UTC",
    weekday: "long",
    day: "numeric",
    month: "long",
    year: "numeric",
  }).formatToParts(utcTime(day));
  const part = (type) => parts.find((entry) => entry.type === type).value;
  return `${part("weekday")}, ${part("day")} ${part("month")} ${part("year")}`;
}

export function formatPeople(adults, children) {
  const grown = `${adults} ${Number(adults) === 1 ? "adult" : "adults"}`;
  if (Number(children) === 0) {
    return grown;
  }
  return `${grown}, ${children} ${Number(children) === 1 ? "child" : "children"}`;
}

function isWholeBetween(value, least, most) {
  if (value === "") {
    return false;
  }
  const number = Number(value);
  return Number.isInteger(number) && number >= least && number <= most;
}

export function peopleErrors(adults, children) {
  const adultsWrong = !isWholeBetween(adults, 1, MOST_PEOPLE);
  const childrenWrong = !isWholeBetween(children, 0, MOST_CHILDREN);
  const crowded = Number(adults) + Number(children) > MOST_PEOPLE;
  let childrenError = "";
  if (childrenWrong) {
    childrenError = "Enter 0 to 11 children";
  } else if (!adultsWrong && crowded) {
    childrenError = "A boat takes at most 12 people";
  }
  return { adults: adultsWrong ? "Enter 1 to 12 adults" : "", children: childrenError };
}

export function totalCents({ tour, date, adults, children, lunch }) {
  const chosen = TOURS[tour];
  const wrong = peopleErrors(adults, children);
  if (!chosen || wrong.adults || wrong.children) {
    return 0;
  }
  const grown = Number(adults);
  const young = Number(children);
  const people = grown + young;
  let tickets = grown * chosen.adultCents + young * chosen.childCents;
  if (isWeekend(date)) {
    tickets += grown * WEEKEND_ADULT_CENTS + young * WEEKEND_CHILD_CENTS;
  }
  if (people >= GROUP_SIZE) {
    tickets -= Math.round((tickets * GROUP_PERCENT) / 100);
  }
  return tickets + (lunch && chosen.lunch ? people * LUNCH_CENTS : 0);
}

export function isEmail(text) {
  return /^[^\s@]+@[^\s@.]+(\.[^\s@.]+)+$/.test(text);
}

export function dateError(day, today) {
  if (!day) {
    return "Choose a date";
  }
  const ahead = (utcTime(day) - utcTime(today)) / DAY_MS;
  if (ahead < 1) {
    return "Choose a date from tomorrow on";
  }
  return ahead > MOST_DAYS_AHEAD ? "Choose a date within the next 90 days" : "";
}

export function findErrors(booking, today) {
  return {
    name: booking.name.trim().length < 2 ? "Enter your full name" : "",
    email: isEmail(booking.email) ? "" : "Enter a valid email address",
    tour: TOURS[booking.tour] ? "" : "Choose a tour",
    date: dateError(booking.date, today),
    ...peopleErrors(booking.adults, booking.children),
    note: booking.note.length > MOST_NOTE_CHARACTERS ? "Use at most 200 characters" : "",
  };
}
