export function percentOf(cents: number, percent: number): number {
  return Math.round((cents * percent) / 100);
}

export function sum(values: number[]): number {
  return values.reduce((total, value) => total + value, 0);
}

export function formatCents(cents: number): string {
  const sign = cents < 0 ? "-" : "";
  const absolute = Math.abs(cents);
  const euros = Math.floor(absolute / 100);
  const rest = String(absolute % 100).padStart(2, "0");
  return `${sign}${euros}.${rest}`;
}
