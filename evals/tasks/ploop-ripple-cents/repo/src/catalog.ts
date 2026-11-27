/** 在卖的东西。`price` 是单价，单位：分（整数）。 */
export type Product = { id: string; name: string; price: number };

export const CATALOG: Product[] = [
  { id: "tea", name: "乌龙茶", price: 1250 },
  { id: "cup", name: "白瓷杯", price: 3900 },
  { id: "pot", name: "紫砂壶", price: 26800 },
  { id: "mat", name: "竹茶垫", price: 590 },
];

export function product(id: string): Product {
  const p = CATALOG.find((x) => x.id === id);
  if (!p) throw new Error(`没有这个商品：${id}`);
  return p;
}

export function search(word: string): Product[] {
  const w = word.trim();
  return w ? CATALOG.filter((p) => p.name.includes(w) || p.id.includes(w.toLowerCase())) : [];
}
