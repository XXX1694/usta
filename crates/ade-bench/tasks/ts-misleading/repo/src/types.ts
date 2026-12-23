export type Tool = {
  id: string;
  name: string;
  dayCents: number;
};

export type Extra = {
  text: string;
  cents: number;
};

export type Rental = {
  id: string;
  toolId: string;
  customer: string;
  from: Date;
  to: Date;
  returnedOn?: Date;
  extras: Extra[];
};

export type RentalView = {
  id: string;
  tool: string;
  customer: string;
  from: string;
  to: string;
  returnedOn: string | null;
  extras: Extra[];
};
