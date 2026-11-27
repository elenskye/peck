/** 分词：英文按词、中文按字，都转小写。 */
export function tokenize(text: string): string[] {
  const out: string[] = [];
  for (const m of text.toLowerCase().matchAll(/[a-z0-9]+|[一-鿿]/g)) out.push(m[0]);
  return out;
}
