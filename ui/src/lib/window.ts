import { getCurrentWindow } from "@tauri-apps/api/window";

export function releaseFocus() {
  const focused = document.activeElement;
  if (focused instanceof HTMLElement) focused.blur();
}

export function keepWindowInFront() {
  setTimeout(() => {
    void getCurrentWindow().setFocus().catch(() => undefined);
  }, 0);
}
