import assert from "node:assert/strict";
import { performance } from "node:perf_hooks";
import test from "node:test";
import { computeVirtualGalleryWindow } from "../src/lib/virtual-gallery.js";
import { nextVirtualIndex } from "../src/lib/virtual-keyboard.js";

test("100k FilePane Gallery와 200k ScanView 행은 DOM 300개 이하 예산을 유지한다", () => {
  const gallery = computeVirtualGalleryWindow({
    itemCount: 100_000,
    columnCount: 8,
    rowHeight: 174,
    viewportHeight: 900,
    scrollTop: 1_000_000,
    overscanRows: 2,
  });
  const scan = computeVirtualGalleryWindow({
    itemCount: 200_000,
    columnCount: 1,
    rowHeight: 32,
    viewportHeight: 900,
    scrollTop: 2_000_000,
    overscanRows: 10,
  });
  assert.ok(gallery.endIndex - gallery.startIndex <= 100);
  assert.ok(scan.endIndex - scan.startIndex <= 300);
});

test("100k logical keyboard 10만 회 계산은 250ms CPU 예산 안에 끝난다", () => {
  let index = 0;
  const started = performance.now();
  for (let count = 0; count < 100_000; count += 1) {
    index = nextVirtualIndex({
      currentIndex: index,
      key: "ArrowRight",
      itemCount: 100_000,
      columnCount: 8,
    });
  }
  const elapsed = performance.now() - started;
  assert.equal(index, 99_999);
  assert.ok(elapsed < 250, `logical navigation ${elapsed.toFixed(2)}ms`);
});
