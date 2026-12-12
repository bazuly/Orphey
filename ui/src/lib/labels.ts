import type { RequestDraft, SavedRequest } from "../types";

export function displayName(name: string, draft: RequestDraft): string {
  const custom = name.trim();
  const prefix = `${draft.method.toUpperCase()} `;
  if (custom.toUpperCase().startsWith(prefix)) {
    const rest = custom.slice(prefix.length).trim();
    if (rest === draft.url.trim()) return rest;
  }
  return custom;
}

export function requestLabel(saved: SavedRequest): string {
  return displayName(saved.name, saved.draft) || saved.draft.url.trim() || "Untitled";
}

export function tabLabel(tab: { name: string; draft: RequestDraft }): string {
  return tab.name.trim() || tab.draft.url.trim() || "Untitled";
}
