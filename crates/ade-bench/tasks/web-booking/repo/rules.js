export const TOURS = {
  harbour: { name: "Harbour tour", adultCents: 1850, childCents: 900, lunch: false },
  island: { name: "Island tour", adultCents: 4200, childCents: 2100, lunch: true },
  sunset: { name: "Sunset tour", adultCents: 3500, childCents: 1750, lunch: true },
};

export const LUNCH_CENTS = 850;
export const GROUP_SIZE = 8;
export const GROUP_PERCENT = 10;

export function formatEuro(cents) {
  return `€${(cents / 100).toFixed(2)}`;
}

export function totalCents({ tour, adults, children, lunch }) {
  const chosen = TOURS[tour];
  if (!chosen) {
    return 0;
  }
  let tickets = adults * chosen.adultCents + children * chosen.childCents;
  if (adults >= GROUP_SIZE) {
    tickets -= Math.round((tickets * GROUP_PERCENT) / 100);
  }
  return tickets + (lunch ? adults * LUNCH_CENTS : 0);
}

export function isEmail(text) {
  return text.includes("@");
}

export function isBookableDate(day, today) {
  return day >= today;
}
