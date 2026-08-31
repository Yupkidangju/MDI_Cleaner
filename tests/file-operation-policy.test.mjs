import assert from "node:assert/strict";
import test from "node:test";
import { createConflictQueue } from "../src/lib/conflict-queue.js";
import { resolveDropOperation } from "../src/lib/drop-operation.js";
import { partitionOperationPaths } from "../src/lib/file-operation-result.js";

test("동시 conflict는 jobId와 conflictId 순서대로 격리된다", () => {
  const queue = createConflictQueue();
  queue.enqueue({ jobId: "job-a", conflictId: "a-1" });
  queue.enqueue({ jobId: "job-b", conflictId: "b-1" });
  assert.deepEqual(queue.current(), { jobId: "job-a", conflictId: "a-1" });
  assert.equal(queue.resolve({ jobId: "job-b", conflictId: "b-1" }), false);
  assert.equal(queue.resolve({ jobId: "job-a", conflictId: "a-1" }), true);
  assert.deepEqual(queue.current(), { jobId: "job-b", conflictId: "b-1" });
});

test("완료된 job의 stale conflict는 queue에서 제거된다", () => {
  const queue = createConflictQueue();
  queue.enqueue({ jobId: "done", conflictId: "1" });
  queue.enqueue({ jobId: "active", conflictId: "2" });
  assert.equal(queue.discardJob("done"), 1);
  assert.equal(queue.current().jobId, "active");
});

test("DnD modifier와 volume 기본값은 Windows 의미를 보존한다", () => {
  const base = { sourcePath: "C:\\source\\a.txt", targetPath: "C:\\target" };
  assert.equal(resolveDropOperation({ ...base, ctrlKey: true }).operation, "copy");
  assert.equal(resolveDropOperation({ ...base, shiftKey: true }).operation, "move");
  assert.equal(resolveDropOperation({ ...base, altKey: true }).operation, "unsupported");
  assert.equal(resolveDropOperation(base).operation, "move");
  assert.equal(resolveDropOperation({ ...base, targetPath: "D:\\target" }).operation, "copy");
  assert.equal(resolveDropOperation({ sourcePath: "\\\\server\\share\\a", targetPath: "\\\\server\\share\\b" }).operation, "move");
  assert.equal(resolveDropOperation({ sourcePath: "\\\\server\\share-a\\a", targetPath: "\\\\server\\share-b\\b" }).operation, "copy");
});

test("부분 완료된 이동은 성공한 원본만 cut 클립보드에서 소비한다", () => {
  const requested = ["C:\\Source\\done.txt", "C:\\Source\\retry.txt"];
  const result = {
    success: 1,
    partial: 1,
    cancelled: false,
    completedPaths: ["c:/source/DONE.txt"],
  };

  assert.deepEqual(partitionOperationPaths(requested, result), {
    completed: ["C:\\Source\\done.txt"],
    remaining: ["C:\\Source\\retry.txt"],
  });
});

test("완료 경로 증거가 없으면 이동 요청을 클립보드에 보존한다", () => {
  const requested = ["C:\\Source\\retry.txt"];
  assert.deepEqual(partitionOperationPaths(requested, { success: 1 }), {
    completed: [],
    remaining: requested,
  });
});
