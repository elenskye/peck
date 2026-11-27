/** 没设过时用的值。 */
export const DEFAULTS = {
  theme: "light" as "light" | "dark",
  fontSize: 14,
  autoSaveSeconds: 5,
  spellCheck: true,
  syncEnabled: false,
  maxHistory: 200,
};

export type Settings = typeof DEFAULTS;
