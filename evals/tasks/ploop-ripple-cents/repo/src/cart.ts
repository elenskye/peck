import { product } from "./catalog.ts";

export type Line = { id: string; qty: number };

/** 购物车小计（元）。 */
export function subtotal(lines: Line[]): number {
  let sum = 0;
  for (const l of lines) sum += product(l.id).price * l.qty;
  return Math.round(sum * 100) / 100;
}
