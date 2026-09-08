import assert from "node:assert/strict";
import test from "node:test";
import { updateSelection } from "../src/lib/selection-model.js";
import { resolveAppShortcut, resolvePaneShortcut } from "../src/lib/shortcut-policy.js";
import { createPaneJobRegistry } from "../src/lib/pane-job-registry.js";
import { createAsyncSemaphore } from "../src/lib/async-semaphore.js";
import { closeTabTransaction } from "../src/lib/tab-close-transaction.js";
import { createTabCloseCoordinator } from "../src/lib/tab-close-coordinator.js";

test("FilePane과 ScanView는 같은 plain Ctrl Shift 선택 모델을 사용한다", () => {
  const ids = ["a", "b", "c", "d"];
  let state = updateSelection({ ids, selected: new Set(), index: 1, anchor: -1 });
  assert.deepEqual([...state.selected], ["b"]);
  state = updateSelection({ ids, selected: state.selected, index: 3, anchor: state.anchor, shiftKey: true });
  assert.deepEqual([...state.selected], ["b", "c", "d"]);
  state = updateSelection({ ids, selected: state.selected, index: 2, anchor: state.anchor, ctrlKey: true });
  assert.deepEqual([...state.selected], ["b", "d"]);
});

test("승인된 app과 pane shortcut matrix가 Windows 의미로 매핑된다", () => {
  assert.equal(resolveAppShortcut({ key: "t", ctrlKey: true }), "new-tab");
  assert.equal(resolveAppShortcut({ key: "w", ctrlKey: true }), "close-tab");
  assert.equal(resolveAppShortcut({ key: "Tab", ctrlKey: true }), "next-tab");
  assert.equal(resolvePaneShortcut({ key: "d", altKey: true }), "focus-address");
  assert.equal(resolvePaneShortcut({ key: "ArrowUp", altKey: true }), "navigate-up");
  assert.equal(resolvePaneShortcut({ key: "f", ctrlKey: true }), "focus-search");
  assert.equal(resolvePaneShortcut({ key: "Enter", altKey: true }), "properties");
  assert.equal(resolvePaneShortcut({ key: "p", altKey: true }), "toggle-preview");
  assert.equal(resolvePaneShortcut({ key: "n", ctrlKey: true, shiftKey: true }), "new-folder");
  assert.equal(resolvePaneShortcut({ key: "n", ctrlKey: true }), null);
});

test("pane job registry는 같은 owner의 중복을 거부하고 전역 8개로 제한한다", () => {
  const registry = createPaneJobRegistry(8);
  assert.equal(registry.start("tab-a:left", "job-a"), true);
  assert.equal(registry.start("tab-a:left", "job-b"), false);
  assert.equal(registry.start("tab-a:right", "job-c"), true);
  for (let index = 0; index < 6; index += 1) {
    assert.equal(registry.start(`tab-${index}:left`, `job-${index}`), true);
  }
  assert.equal(registry.start("overflow:left", "job-overflow"), false);
  assert.equal(registry.finishOwner("tab-a:left", "job-b"), false);
  assert.equal(registry.finishOwner("tab-a:left", "job-a"), true);
  assert.equal(registry.start("overflow:left", "job-after-finish"), true);
});

test("pane job store는 progress와 terminal snapshot을 즉시 replay한다", () => {
  const registry = createPaneJobRegistry(8);
  assert.equal(registry.start("tab-a:left", "job-a", "move"), true);
  registry.updateProgress("job-a", { bytesDone: 64, totalBytes: 128 });
  const replayed = [];
  const unsubscribe = registry.subscribeJob("job-a", (snapshot) => replayed.push(snapshot));
  assert.equal(replayed.at(-1).progress.bytesDone, 64);
  registry.finishOwner("tab-a:left", "job-a", { errors: [] });
  assert.equal(replayed.at(-1).status, "completed");
  assert.equal(registry.active("tab-a:left"), "");
  assert.equal(registry.snapshotJob("job-a").status, "completed");
  unsubscribe();
});

test("job lifecycle은 failed/cancel과 terminal retention을 bounded 처리한다", () => {
  const registry = createPaneJobRegistry(8, { maxTerminal: 64, terminalTtlMs: 600_000 });
  registry.start("tab-a:left", "failed", "file");
  registry.finishFailed("failed", { errors: ["IO_ERROR"] });
  assert.equal(registry.snapshotJob("failed").status, "failed");
  registry.start("tab-a:right", "cancelled", "archive");
  registry.requestCancel("cancelled");
  registry.finishCancelled("cancelled", { errors: ["CANCELLED"] });
  assert.equal(registry.snapshotJob("cancelled").status, "cancelled");
  for (let index = 0; index < 10_000; index += 1) {
    const owner = `tab-${index}:left`;
    const jobId = `done-${index}`;
    registry.start(owner, jobId);
    registry.finishSuccess(jobId, {});
  }
  assert.ok(registry.stats().jobs <= 64);
  assert.equal(registry.stats().subscribers, 0);
  let clock = 0;
  const ttlRegistry = createPaneJobRegistry(8, { maxTerminal: 64, terminalTtlMs: 10, now: () => clock });
  ttlRegistry.start("ttl:left", "ttl-job");
  ttlRegistry.finishSuccess("ttl-job", {});
  clock = 11;
  ttlRegistry.start("next:left", "next-job");
  assert.equal(ttlRegistry.snapshotJob("ttl-job"), null);
});

test("closeTab lifecycle은 양쪽 job을 cancelling으로 만들고 owner를 정리한다", () => {
  const registry = createPaneJobRegistry(8);
  registry.start("tab-a:left", "left-job");
  registry.start("tab-a:right", "right-job", "archive");
  assert.deepEqual(registry.requestTabClose("tab-a").map((job) => job.jobId).sort(), ["left-job", "right-job"]);
  assert.equal(registry.snapshotJob("left-job").status, "cancelling");
  assert.throws(() => registry.detachTab("tab-a"), /JOB_ACTIVE_AT_DETACH/);
  registry.finishCancelled("left-job");
  registry.finishCancelled("right-job");
  registry.detachTab("tab-a");
  assert.equal(registry.snapshotOwner("tab-a:left"), null);
});

test("tab close transaction은 cancel ack와 cancelled terminal 뒤에만 detach한다", async () => {
  const registry = createPaneJobRegistry(8);
  registry.start("tab-a:left", "job-a");
  const closed = await closeTabTransaction({
    tabId: "tab-a",
    registry,
    cancelJob: async (job) => {
      assert.equal(job.jobId, "job-a");
      registry.finishCancelled("job-a", { errors: ["FILE_OP_CANCELLED"] });
    },
    timeoutMs: 100,
  });
  assert.equal(closed.length, 1);
  assert.equal(registry.snapshotOwner("tab-a:left"), null);
});

test("tab close transaction은 cancel reject에서 fail-closed로 owner를 유지한다", async () => {
  const registry = createPaneJobRegistry(8);
  registry.start("tab-a:left", "job-a");
  await assert.rejects(() => closeTabTransaction({
    tabId: "tab-a",
    registry,
    cancelJob: async () => { throw new Error("INJECTED_CANCEL_FAILURE"); },
    timeoutMs: 20,
  }), /INJECTED_CANCEL_FAILURE/);
  assert.equal(registry.snapshotOwner("tab-a:left").status, "cancel_failed");
  assert.equal(registry.active("tab-a:left"), "job-a");
});

test("App close coordinator는 delayed cancel barrier에서 서로 다른 close를 직렬화한다", async () => {
  let tabs = ["tab-a", "tab-b", "tab-c", "tab-d"].map((id) => ({ id }));
  let activeTabId = "tab-a";
  let releaseBarrier;
  let barrierEntered;
  const entered = new Promise((resolve) => { barrierEntered = resolve; });
  const barrier = new Promise((resolve) => { releaseBarrier = resolve; });
  let activeTransactions = 0;
  let peakTransactions = 0;
  const sources = [];

  const coordinator = createTabCloseCoordinator({
    readTabs: () => tabs,
    readActiveTabId: () => activeTabId,
    runTransaction: async (tabId, context) => {
      activeTransactions += 1;
      peakTransactions = Math.max(peakTransactions, activeTransactions);
      sources.push(context.source);
      if (tabId === "tab-a") {
        barrierEntered();
        await barrier;
      }
      activeTransactions -= 1;
    },
    commitClose: ({ remainingTabs, nextActiveTabId }) => {
      tabs = remainingTabs;
      activeTabId = nextActiveTabId;
    },
  });

  const mouseClose = coordinator.requestClose("tab-a", { source: "mouse-x" });
  await entered;
  const deleteClose = coordinator.requestClose("tab-b", { source: "tab-delete" });
  const programmaticClose = coordinator.requestClose("tab-c", { source: "programmatic" });

  assert.deepEqual([...coordinator.reservedTabIds()].sort(), ["tab-a", "tab-b", "tab-c"]);
  assert.equal(coordinator.canRequestClose("tab-d"), false);
  releaseBarrier();

  assert.deepEqual(await Promise.all([mouseClose, deleteClose, programmaticClose]), [true, true, true]);
  assert.equal(peakTransactions, 1);
  assert.deepEqual(sources, ["mouse-x", "tab-delete", "programmatic"]);
  assert.deepEqual(tabs.map((tab) => tab.id), ["tab-d"]);
  assert.equal(activeTabId, "tab-d");
});

test("App close coordinator는 최소 한 탭 예약과 유효 activeTabId를 보장한다", async () => {
  let tabs = ["tab-a", "tab-b"].map((id) => ({ id }));
  let activeTabId = "tab-a";
  let releaseBarrier;
  let barrierEntered;
  const entered = new Promise((resolve) => { barrierEntered = resolve; });
  const barrier = new Promise((resolve) => { releaseBarrier = resolve; });

  const coordinator = createTabCloseCoordinator({
    readTabs: () => tabs,
    readActiveTabId: () => activeTabId,
    runTransaction: async () => {
      barrierEntered();
      await barrier;
    },
    commitClose: ({ remainingTabs, nextActiveTabId }) => {
      tabs = remainingTabs;
      activeTabId = nextActiveTabId;
    },
  });

  const firstClose = coordinator.requestClose("tab-a", { source: "mouse-x" });
  await entered;
  assert.equal(await coordinator.requestClose("tab-b", { source: "tab-delete" }), false);
  assert.equal(await coordinator.requestClose("tab-a", { source: "programmatic" }), false);
  releaseBarrier();

  assert.equal(await firstClose, true);
  assert.deepEqual(tabs.map((tab) => tab.id), ["tab-b"]);
  assert.equal(activeTabId, "tab-b");
});

test("terminal TTL은 새 mutation 없이 read 시점에 만료된다", () => {
  let clock = 0;
  const registry = createPaneJobRegistry(8, { terminalTtlMs: 10, now: () => clock });
  registry.start("ttl:left", "ttl-job");
  registry.finishSuccess("ttl-job", {});
  clock = 11;
  assert.equal(registry.snapshotJob("ttl-job"), null);
});

test("thumbnail decode semaphore는 앱 전체 동시 작업 상한을 지킨다", async () => {
  const semaphore = createAsyncSemaphore(2);
  let active = 0;
  let peak = 0;
  const jobs = Array.from({ length: 6 }, (_, index) => semaphore.run(async () => {
    active += 1;
    peak = Math.max(peak, active);
    await new Promise((resolve) => setTimeout(resolve, 2));
    active -= 1;
    return index;
  }));
  assert.deepEqual(await Promise.all(jobs), [0, 1, 2, 3, 4, 5]);
  assert.equal(peak, 2);
});
