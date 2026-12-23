import type { Catalog, Product } from "./catalog.ts";

export type CartLine = {
  product: Product;
  quantity: number;
};

export type CartSnapshot = {
  items: { sku: string; quantity: number }[];
};

function requireQuantity(quantity: number): void {
  if (!Number.isInteger(quantity) || quantity < 1) {
    throw new Error(`bad quantity: ${quantity}`);
  }
}

export class Cart {
  private readonly catalog: Catalog;
  private readonly quantities = new Map<string, number>();

  constructor(catalog: Catalog) {
    this.catalog = catalog;
  }

  static restore(catalog: Catalog, snapshot: CartSnapshot): Cart {
    const cart = new Cart(catalog);
    for (const item of snapshot.items) {
      if (catalog.has(item.sku)) {
        cart.add(item.sku, item.quantity);
      }
    }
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

  snapshot(): CartSnapshot {
    return {
      items: [...this.quantities].map(([sku, quantity]) => ({ sku, quantity })),
    };
  }
}
