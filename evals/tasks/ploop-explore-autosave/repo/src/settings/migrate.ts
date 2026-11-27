/** 老版本存的设置：`dark_mode: true` 换成 `theme: "dark"`，`font` 换成 `font_size`。 */
export function migrate(disk: Record<string, unknown>): Record<string, unknown> {
  const out = { ...disk };
  if ("dark_mode" in out) {
    if (!("theme" in out)) out.theme = out.dark_mode ? "dark" : "light";
    delete out.dark_mode;
  }
  if ("font" in out && !("font_size" in out)) {
    out.font_size = out.font;
    delete out.font;
  }
  return out;
}
