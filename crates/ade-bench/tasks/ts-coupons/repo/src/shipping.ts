export type ShippingMethod = "standard" | "express";

export const STANDARD_CENTS = 490;
export const EXPRESS_CENTS = 1250;
export const FREE_STANDARD_FROM_CENTS = 5000;

export function shippingPrice(method: ShippingMethod, goodsCents: number): number {
  if (method === "express") {
    return EXPRESS_CENTS;
  }
  return goodsCents >= FREE_STANDARD_FROM_CENTS ? 0 : STANDARD_CENTS;
}
