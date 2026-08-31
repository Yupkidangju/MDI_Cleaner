import assert from "node:assert/strict";
import test from "node:test";
import { selectVerifiedDuplicates } from "../src/lib/exact-selection.js";

test("자동 선택은 exactVerified와 전체 hash가 같은 항목만 고른다", () => {
  const files = [
    { id: "keep", groupId: "g1", exactVerified: true, contentHash: "full-a", sizeBytes: 10, modifiedTicks: "20" },
    { id: "delete", groupId: "g1", exactVerified: true, contentHash: "full-a", sizeBytes: 10, modifiedTicks: "10" },
    { id: "heuristic", groupId: "g1", exactVerified: true, contentHash: "full-b", sizeBytes: 10, modifiedTicks: "5" },
    { id: "stale", groupId: "g1", exactVerified: false, contentHash: "full-a", sizeBytes: 10, modifiedTicks: "1" },
  ];

  assert.deepEqual([...selectVerifiedDuplicates(files)], ["delete"]);
});

test("검증된 exact 쌍이 없는 heuristic 그룹은 자동 선택하지 않는다", () => {
  const files = [
    { id: "a", groupId: "g2", exactVerified: true, contentHash: "one", sizeBytes: 10, modifiedTicks: "20" },
    { id: "b", groupId: "g2", exactVerified: true, contentHash: "two", sizeBytes: 10, modifiedTicks: "10" },
  ];
  assert.equal(selectVerifiedDuplicates(files).size, 0);
});
