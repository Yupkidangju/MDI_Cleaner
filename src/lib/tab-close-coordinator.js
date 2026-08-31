export function createTabCloseCoordinator({
  readTabs,
  readActiveTabId,
  runTransaction,
  commitClose,
  onReservationsChanged = () => {},
  onError = () => {},
}) {
  const reservations = new Set();
  let queue = Promise.resolve();

  function notifyReservations() {
    onReservationsChanged(new Set(reservations));
  }

  function canRequestClose(tabId) {
    const tabs = readTabs();
    return tabs.some((tab) => tab.id === tabId)
      && !reservations.has(tabId)
      && tabs.length - reservations.size > 1;
  }

  function requestClose(tabId, context = {}) {
    // 예약은 첫 await 전에 완료해 같은 이벤트 루프 tick의 경쟁 요청도 최소 한 탭을 남긴다.
    if (!canRequestClose(tabId)) return Promise.resolve(false);
    reservations.add(tabId);
    notifyReservations();

    const task = queue.then(async () => {
      const beforeTransaction = readTabs();
      if (beforeTransaction.length <= 1 || !beforeTransaction.some((tab) => tab.id === tabId)) {
        return false;
      }

      await runTransaction(tabId, context);

      // 장시간 취소 대기 중 탭 상태가 바뀌었을 수 있으므로 commit 직전에 불변조건을 다시 계산한다.
      const latestTabs = readTabs();
      const removedIndex = latestTabs.findIndex((tab) => tab.id === tabId);
      if (removedIndex < 0 || latestTabs.length <= 1) return false;
      const remainingTabs = latestTabs.filter((tab) => tab.id !== tabId);
      if (remainingTabs.length < 1) throw new Error("TAB_CLOSE_MINIMUM_INVARIANT");

      const currentActiveTabId = readActiveTabId();
      const nextActiveTabId = remainingTabs.some((tab) => tab.id === currentActiveTabId)
        ? currentActiveTabId
        : remainingTabs[Math.min(removedIndex, remainingTabs.length - 1)].id;
      commitClose({ tabId, remainingTabs, nextActiveTabId, context });
      return true;
    }).catch((error) => {
      onError(error, tabId, context);
      return false;
    }).finally(() => {
      reservations.delete(tabId);
      notifyReservations();
    });

    // 실패를 다음 close로 전파하지 않되 모든 transaction은 앞선 finally까지 직렬로 기다린다.
    queue = task.then(() => undefined, () => undefined);
    return task;
  }

  return {
    requestClose,
    canRequestClose,
    reservedTabIds: () => new Set(reservations),
  };
}
