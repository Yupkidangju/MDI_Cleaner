import assert from "node:assert/strict";
import test from "node:test";
import {
  createCommandRouter,
  isEditableShortcutTarget,
  isModalShortcutSuspended,
} from "../src/lib/command-router.js";

test("command router는 최신 owner 하나에만 명령을 전달한다", () => {
  const calls = [];
  const router = createCommandRouter();
  const releaseA = router.register(
    { tabId: "tab-a", side: "left", view: "files" },
    { delete: () => calls.push("a") },
  );
  const releaseB = router.register(
    { tabId: "tab-a", side: "right", view: "scan" },
    { delete: () => calls.push("b") },
  );

  releaseA();
  assert.equal(router.execute("delete"), true);
  assert.deepEqual(calls, ["b"]);
  assert.deepEqual(router.getActive().owner, {
    tabId: "tab-a",
    side: "right",
    view: "scan",
    generation: 2,
  });
  releaseB();
  assert.equal(router.execute("delete"), false);
});

test("editable target과 열린 modal은 파일 shortcut을 중단한다", () => {
  assert.equal(isEditableShortcutTarget({ tagName: "INPUT" }), true);
  assert.equal(isEditableShortcutTarget({ tagName: "DIV", isContentEditable: true }), true);
  assert.equal(isEditableShortcutTarget({ tagName: "DIV", closest: () => null }), false);
  assert.equal(
    isModalShortcutSuspended({ querySelector: (selector) => selector.includes("aria-modal") ? {} : null }),
    true,
  );
  assert.equal(isModalShortcutSuspended({ querySelector: () => null }), false);
});
