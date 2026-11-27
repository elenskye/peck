/** 满 99 元包邮，不然 8 元。 */
export const FREE_OVER = 99;
export const FEE = 8;

export function shippingFee(subtotal: number): number {
  return subtotal >= FREE_OVER ? 0 : FEE;
}
