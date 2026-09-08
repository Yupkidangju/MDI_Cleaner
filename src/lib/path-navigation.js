export function breadcrumbItems(path) {
  if (!path) return [];
  let normalized = path.replace(/^\\\\\?\\UNC\\/i, '\\\\').replace(/^\\\\\?\\/, '').replace(/\//g, '\\');
  const unc = normalized.startsWith('\\\\');
  const parts = normalized.split('\\').filter(Boolean);
  if (!parts.length) return [];
  const root = unc ? `\\\\${parts.splice(0, 2).join('\\')}` : `${parts.shift()}\\`;
  let current = root;
  return [{ label: root, path: root }, ...parts.map(label => {
    current = `${current.replace(/\\$/, '')}\\${label}`;
    return { label, path: current };
  })];
}

export function parentPath(path) {
  const items = breadcrumbItems(path);
  return items.length > 1 ? items.at(-2).path : '';
}
