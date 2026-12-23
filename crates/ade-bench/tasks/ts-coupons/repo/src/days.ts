const SHOP_ZONE = "Europe/Vienna";

const formatter = new Intl.DateTimeFormat("en-GB", {
  timeZone: SHOP_ZONE,
  year: "numeric",
  month: "2-digit",
  day: "2-digit",
});

export function shopDay(moment: Date): string {
  const parts = new Map(
    formatter.formatToParts(moment).map((part) => [part.type, part.value]),
  );
  return `${parts.get("year")}-${parts.get("month")}-${parts.get("day")}`;
}
