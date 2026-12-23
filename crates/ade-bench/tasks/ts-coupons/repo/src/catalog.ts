export type Product = {
  sku: string;
  name: string;
  category: string;
  priceCents: number;
};

export class Catalog {
  private readonly products = new Map<string, Product>();

  constructor(products: Product[]) {
    for (const product of products) {
      if (this.products.has(product.sku)) {
        throw new Error(`duplicate sku: ${product.sku}`);
      }
      if (!Number.isInteger(product.priceCents) || product.priceCents < 0) {
        throw new Error(`bad price: ${product.sku}`);
      }
      this.products.set(product.sku, product);
    }
  }

  find(sku: string): Product {
    const product = this.products.get(sku);
    if (!product) {
      throw new Error(`unknown product: ${sku}`);
    }
    return product;
  }

  has(sku: string): boolean {
    return this.products.has(sku);
  }

  inCategory(category: string): Product[] {
    return [...this.products.values()].filter(
      (product) => product.category === category,
    );
  }
}

export const shopCatalog = new Catalog([
  { sku: "TEA-GREEN", name: "Green tea 100 g", category: "tea", priceCents: 490 },
  { sku: "TEA-MINT", name: "Mint tea 50 g", category: "tea", priceCents: 335 },
  { sku: "TEA-EARL", name: "Earl Grey 250 g", category: "tea", priceCents: 1275 },
  { sku: "CUP", name: "Stoneware cup", category: "kitchen", priceCents: 1190 },
  { sku: "POT", name: "Cast iron teapot", category: "kitchen", priceCents: 5450 },
  { sku: "CANDLE", name: "Beeswax candle", category: "home", priceCents: 299 },
  { sku: "BLANKET", name: "Wool blanket", category: "home", priceCents: 7990 },
  { sku: "CARD", name: "Greeting card", category: "paper", priceCents: 250 },
]);
