import type { Catalog, Product } from "./catalog.ts";
import {
  canJoin,
  misfit,
  normalizeCode,
  type ApplyResult,
  type Coupon,
} from "./coupons.ts";
import { subtotalOf } from "./pricing.ts";

export type CartLine = {
  product: Product;
  quantity: number;
};

export type CartSnapshot = {
  items: { sku: string; quantity: number }[];
  coupons?: string[];
};

function requireQuantity(quantity: number): void {
  if (!Number.isInteger(quantity) || quantity < 1) {
    throw new Error(`bad quantity: ${quantity}`);
  }
}

export class Cart {
  private readonly catalog: Catalog;
  private readonly couponList: Coupon[];
  private readonly quantities = new Map<string, number>();
  private applied: Coupon[] = [];

  constructor(catalog: Catalog, coupons: Coupon[] = []) {
    this.catalog = catalog;
    this.couponList = coupons;
  }

  static restore(
    catalog: Catalog,
    snapshot: CartSnapshot,
    coupons: Coupon[] = [],
  ): Cart {
    const cart = new Cart(catalog, coupons);
    for (const item of snapshot.items) {
      if (catalog.has(item.sku)) {
        cart.add(item.sku, item.quantity);
      }
    }
    cart.applied = (snapshot.coupons ?? []).flatMap((code) => cart.findCoupon(code) ?? []);
    return cart;
  }

  add(sku: string, quantity = 1): void {
    requireQuantity(quantity);
    const product = this.catalog.find(sku);
    const present = this.quantities.get(product.sku) ?? 0;
    this.quantities.set(product.sku, present + quantity);
  }

  setQuantity(sku: string, quantity: number): void {
    if (!this.quantities.has(sku)) {
      throw new Error(`not in the cart: ${sku}`);
    }
    if (quantity === 0) {
      this.quantities.delete(sku);
      return;
    }
    requireQuantity(quantity);
    this.quantities.set(sku, quantity);
  }

  remove(sku: string): boolean {
    return this.quantities.delete(sku);
  }

  clear(): void {
    this.quantities.clear();
    this.applied = [];
  }

  isEmpty(): boolean {
    return this.quantities.size === 0;
  }

  count(): number {
    return [...this.quantities.values()].reduce((all, one) => all + one, 0);
  }

  lines(): CartLine[] {
    return [...this.quantities].map(([sku, quantity]) => ({
      product: this.catalog.find(sku),
      quantity,
    }));
  }

  applyCoupon(code: string, now: Date = new Date()): ApplyResult {
    const coupon = this.findCoupon(code);
    if (!coupon) {
      return { ok: false, reason: "unknown" };
    }
    if (this.applied.includes(coupon)) {
      return { ok: false, reason: "already-applied" };
    }
    const lines = this.lines();
    const reason = misfit(coupon, lines, subtotalOf(lines), now);
    if (reason) {
      return { ok: false, reason };
    }
    if (!canJoin(coupon, this.applied)) {
      return { ok: false, reason: "not-stackable" };
    }
    this.applied.push(coupon);
    return { ok: true, code: coupon.code };
  }

  removeCoupon(code: string): boolean {
    const coupon = this.findCoupon(code);
    if (!coupon || !this.applied.includes(coupon)) {
      return false;
    }
    this.applied = this.applied.filter((other) => other !== coupon);
    return true;
  }

  coupons(): string[] {
    return this.applied.map((coupon) => coupon.code);
  }

  appliedCoupons(): Coupon[] {
    return [...this.applied];
  }

  snapshot(): CartSnapshot {
    const items = [...this.quantities].map(([sku, quantity]) => ({ sku, quantity }));
    return this.applied.length > 0 ? { items, coupons: this.coupons() } : { items };
  }

  private findCoupon(code: string): Coupon | undefined {
    const wanted = normalizeCode(code);
    return this.couponList.find((coupon) => normalizeCode(coupon.code) === wanted);
  }
}
