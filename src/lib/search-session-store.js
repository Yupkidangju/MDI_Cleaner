/** 탭·패널 검색 상태를 컴포넌트 수명주기와 분리해 보존한다. */
export function createSearchSessionStore(cancel = () => {}) {
    const sessions = new Map();
    const closedTabs = new Set();
    const key = (tabId, side) => `${tabId}:${side}`;
    return {
        get(tabId, side) {
            return sessions.get(key(tabId, side));
        },
        save(tabId, side, state) {
            if (closedTabs.has(tabId)) return false;
            sessions.set(key(tabId, side), state);
            return true;
        },
        closeTab(tabId) {
            closedTabs.add(tabId);
            for (const sessionKey of sessions.keys()) {
                if (sessionKey.startsWith(`${tabId}:`)) {
                    const session = sessions.get(sessionKey);
                    if (session?.activeSearchId && session.searchRunning) cancel(session.activeSearchId);
                    sessions.delete(sessionKey);
                }
            }
        },
        has(tabId, side) {
            return sessions.has(key(tabId, side));
        },
    };
}
