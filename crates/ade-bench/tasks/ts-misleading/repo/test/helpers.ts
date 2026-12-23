import { readFileSync } from "node:fs";
import { createApp, type App } from "../src/app.ts";
import { parseDay } from "../src/days.ts";
import type { DataFile } from "../src/store.ts";

export function shopData(): DataFile {
  return JSON.parse(readFileSync(new URL("../data/rentals.json", import.meta.url), "utf8"));
}

export function openShop(today = "2026-05-11", data = shopData()): App {
  return createApp(data, () => parseDay(today));
}
