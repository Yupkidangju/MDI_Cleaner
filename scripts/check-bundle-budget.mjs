import assert from "node:assert/strict";
import { readdir, readFile } from "node:fs/promises";
import { gzipSync } from "node:zlib";

const assetDir = new URL("../dist/assets/", import.meta.url);
const files = await readdir(assetDir);
const report = [];
for (const name of files) {
  if (!name.endsWith(".js") && !name.endsWith(".css")) continue;
  const bytes = await readFile(new URL(name, assetDir));
  const gzipBytes = gzipSync(bytes).byteLength;
  const limit = name.endsWith(".js") ? 200 * 1024 : 50 * 1024;
  assert.ok(gzipBytes <= limit, `${name} gzip ${gzipBytes} > ${limit}`);
  report.push({ name, gzipBytes, limit });
}
assert.ok(report.some((item) => item.name.endsWith(".js")), "JavaScript bundle missing");
assert.ok(report.some((item) => item.name.endsWith(".css")), "CSS bundle missing");
console.log(JSON.stringify(report));
