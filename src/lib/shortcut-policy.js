function normalizedKey(input) {
  return String(input?.key || "").toLowerCase();
}

export function resolveAppShortcut(input) {
  const key = normalizedKey(input);
  if (!input?.ctrlKey || input.altKey) return null;
  if (key === "t") return "new-tab";
  if (key === "w") return "close-tab";
  if (key === "tab") return input.shiftKey ? "previous-tab" : "next-tab";
  return null;
}

export function resolvePaneShortcut(input) {
  const key = normalizedKey(input);
  if (input?.altKey && !input.ctrlKey) {
    if (key === "d") return "focus-address";
    if (key === "arrowleft") return "navigate-back";
    if (key === "arrowright") return "navigate-forward";
    if (key === "arrowup") return "navigate-up";
    if (key === "enter") return "properties";
    if (key === "p") return "toggle-preview";
  }
  if (input?.ctrlKey && !input.altKey && (key === "e" || key === "f")) {
    return "focus-search";
  }
  if (input?.ctrlKey && input.shiftKey && !input.altKey && key === "n") {
    return "new-folder";
  }
  return null;
}
