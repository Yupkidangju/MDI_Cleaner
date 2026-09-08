export function createCommandRouter() {
  let generation = 0;
  let active = null;

  return {
    register(owner, commands) {
      const token = ++generation;
      active = {
        owner: { ...owner, generation: token },
        commands: { ...commands },
        token,
      };
      return () => {
        if (active?.token === token) active = null;
      };
    },
    getActive() {
      if (!active) return null;
      return { owner: { ...active.owner }, commands: active.commands };
    },
    execute(name, ...args) {
      const command = active?.commands?.[name];
      if (typeof command !== "function") return false;
      command(...args);
      return true;
    },
    clear() {
      active = null;
    },
  };
}

export function isEditableShortcutTarget(target) {
  if (!target) return false;
  const tag = String(target.tagName || "").toUpperCase();
  if (["INPUT", "TEXTAREA", "SELECT"].includes(tag) || target.isContentEditable) return true;
  return Boolean(target.closest?.('input, textarea, select, [contenteditable="true"], [role="textbox"]'));
}

export function isModalShortcutSuspended(documentLike = globalThis.document) {
  return Boolean(documentLike?.querySelector?.('[aria-modal="true"]') || documentLike?.querySelector?.('[role="menu"]'));
}

export const commandRouter = createCommandRouter();
