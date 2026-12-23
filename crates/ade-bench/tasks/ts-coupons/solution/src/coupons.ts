import type { CartLine } from "./cart.ts";
import { shopDay } from "./days.ts";

export type Coupon = {
  code: string;
  kind: "percent" | "amount" | "shipping";
  value: number;
  category?: string;
  minimumCents?: number;
  firstDay: string;
  lastDay: string;
  stacks?: boolean;
};

export type MisfitReason = "not-started" | "expired" | "no-match" | "minimum";

export type RefusalReason =
  | MisfitReason
  | "unknown"
  | "already-applied"
  | "not-stackable";

export type ApplyResult =
  | { ok: true; code: string }
  | { ok: false; reason: RefusalReason };

export function normalizeCode(code: string): string {
  return code.trim().toUpperCase();
}

export function covers(coupon: Coupon, category: string): boolean {
  return coupon.category === undefined || coupon.category === category;
}

export function isExclusive(coupon: Coupon): boolean {
  return coupon.kind !== "shipping" && coupon.stacks !== true;
}

export function canJoin(coupon: Coupon, present: Coupon[]): boolean {
  if (coupon.kind === "shipping") {
    return present.every((other) => other.kind !== "shipping");
  }
  const rivals = present.filter((other) => other.kind !== "shipping");
  return rivals.length === 0 || ![coupon, ...rivals].some(isExclusive);
}

export function misfit(
  coupon: Coupon,
  lines: CartLine[],
  subtotalCents: number,
  now: Date,
): MisfitReason | undefined {
  const today = shopDay(now);
  if (today < coupon.firstDay) {
    return "not-started";
  }
  if (today > coupon.lastDay) {
    return "expired";
  }
  if (!lines.some((line) => covers(coupon, line.product.category))) {
    return "no-match";
  }
  if (subtotalCents < (coupon.minimumCents ?? 0)) {
    return "minimum";
  }
  return undefined;
}
