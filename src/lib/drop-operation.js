function volumeKey(path) {
  const normalized = String(path || "").replace(/\//g, "\\");
  if (normalized.startsWith("\\\\")) {
    const parts = normalized.slice(2).split("\\").filter(Boolean);
    return parts.length >= 2 ? `unc:${parts[0].toLowerCase()}/${parts[1].toLowerCase()}` : "";
  }
  const drive = normalized.match(/^([a-zA-Z]):\\/);
  return drive ? `drive:${drive[1].toLowerCase()}` : "";
}

export function resolveDropOperation({
  sourcePath,
  targetPath,
  ctrlKey = false,
  shiftKey = false,
  altKey = false,
}) {
  if (altKey || (ctrlKey && shiftKey)) {
    return { operation: "unsupported", reason: "link-not-supported" };
  }
  if (ctrlKey) return { operation: "copy", reason: "ctrl" };
  if (shiftKey) return { operation: "move", reason: "shift" };
  const sourceVolume = volumeKey(sourcePath);
  const targetVolume = volumeKey(targetPath);
  return sourceVolume && sourceVolume === targetVolume
    ? { operation: "move", reason: "same-volume" }
    : { operation: "copy", reason: "cross-volume" };
}
