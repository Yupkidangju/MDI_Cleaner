import test from "node:test";
import assert from "node:assert/strict";
import {
  nextVirtualIndex,
  scrollTopForVirtualIndex,
} from "../src/lib/virtual-keyboard.js";

test("가상 gallery는 DOM 범위가 아니라 전체 logical index로 이동한다", () => {
  let index = 0;
  for (let count = 0; count < 1_000; count += 1) {
    index = nextVirtualIndex({
      currentIndex: index,
      key: "ArrowRight",
      itemCount: 100_000,
      columnCount: 4,
    });
  }
  assert.equal(index, 1_000);
  assert.equal(nextVirtualIndex({ currentIndex: 1_000, key: "ArrowDown", itemCount: 100_000, columnCount: 4 }), 1_004);
  assert.equal(nextVirtualIndex({ currentIndex: 1_000, key: "Home", itemCount: 100_000, columnCount: 4 }), 0);
  assert.equal(nextVirtualIndex({ currentIndex: 1_000, key: "End", itemCount: 100_000, columnCount: 4 }), 99_999);
});

test("offscreen logical index는 보이도록 scrollTop을 계산한다", () => {
  assert.equal(scrollTopForVirtualIndex({ index: 24, rowHeight: 174, columnCount: 4, viewportHeight: 522, scrollTop: 0 }), 696);
  assert.equal(scrollTopForVirtualIndex({ index: 4, rowHeight: 174, columnCount: 4, viewportHeight: 522, scrollTop: 696 }), 174);
});
