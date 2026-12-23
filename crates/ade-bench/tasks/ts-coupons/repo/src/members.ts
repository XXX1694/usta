import { shopDay } from "./days.ts";

export type Member = {
  tier: "silver" | "gold";
  lastDay: string;
};

const PERCENT_BY_TIER = { silver: 3, gold: 5 };

export function memberPercentOn(member: Member | undefined, now: Date): number {
  if (!member || shopDay(now) > member.lastDay) {
    return 0;
  }
  return PERCENT_BY_TIER[member.tier];
}
