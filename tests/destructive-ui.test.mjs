import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import test from "node:test";

const root = new URL("../", import.meta.url);
const read = (path) => readFile(new URL(path, root), "utf8");

test("FolderTree child 삭제는 확인 dialog와 item 결과를 사용하고 root 삭제 CTA는 만들지 않는다", async () => {
  const tree = await read("src/components/FolderTree.svelte");
  assert.match(tree, /import ConfirmDialog/);
  assert.match(tree, /requestTreeDelete/);
  assert.match(tree, /<ConfirmDialog/);
  assert.match(tree, /\.\.\.\(!root[\s\S]*requestTreeDelete/);
  assert.match(tree, /result\.errors/);
  assert.match(tree, /result\.success/);
});

test("ScanView는 구현되지 않은 Undo shortcut과 CTA를 노출하지 않는다", async () => {
  const scan = await read("src/components/ScanView.svelte");
  assert.doesNotMatch(scan, /doUndo|deleteStack|restoreFromRecycle|restoreUnsupportedTitle/);
  assert.doesNotMatch(scan, /key === "z"/);
});
