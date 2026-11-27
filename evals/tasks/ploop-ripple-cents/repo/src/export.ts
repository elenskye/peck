import { CATALOG } from "./catalog.ts";

/** 商品表导出成 CSV：id,名称,单价（元，两位小数）。 */
export function catalogCsv(): string {
  const rows = CATALOG.map((p) => `${p.id},${p.name},${p.price.toFixed(2)}`);
  return ["id,名称,单价", ...rows].join("\n") + "\n";
}
