import { parseDay } from "./days.ts";
import { notFound } from "./errors.ts";
import type { Extra, Rental, Tool } from "./types.ts";

export type DataFile = {
  tools: Tool[];
  rentals: {
    id: string;
    tool: string;
    customer: string;
    from: string;
    to: string;
    returnedOn?: string;
    extras?: Extra[];
  }[];
};

export class Store {
  private readonly tools = new Map<string, Tool>();
  private readonly rentals = new Map<string, Rental>();

  static fromData(data: DataFile): Store {
    const store = new Store();
    for (const tool of data.tools) {
      store.tools.set(tool.id, tool);
    }
    for (const entry of data.rentals) {
      store.save({
        id: entry.id,
        toolId: store.tool(entry.tool).id,
        customer: entry.customer,
        from: parseDay(entry.from),
        to: parseDay(entry.to),
        returnedOn: entry.returnedOn ? parseDay(entry.returnedOn) : undefined,
        extras: entry.extras ?? [],
      });
    }
    return store;
  }

  tool(id: string): Tool {
    const tool = this.tools.get(id);
    if (!tool) {
      throw notFound(`no such tool: ${id}`);
    }
    return { ...tool };
  }

  allTools(): Tool[] {
    return [...this.tools.values()].map((tool) => ({ ...tool }));
  }

  rental(id: string): Rental {
    const rental = this.rentals.get(id);
    if (!rental) {
      throw notFound(`no such rental: ${id}`);
    }
    return structuredClone(rental);
  }

  allRentals(): Rental[] {
    return [...this.rentals.values()]
      .map((rental) => structuredClone(rental))
      .sort((a, b) => a.from.getTime() - b.from.getTime() || a.id.localeCompare(b.id));
  }

  rentalsOf(toolId: string): Rental[] {
    return this.allRentals().filter((rental) => rental.toolId === toolId);
  }

  save(rental: Rental): void {
    this.rentals.set(rental.id, structuredClone(rental));
  }

  nextRentalId(): string {
    const numbers = [...this.rentals.keys()].map((id) => Number(id.slice(2)));
    return `r-${Math.max(100, ...numbers) + 1}`;
  }
}
