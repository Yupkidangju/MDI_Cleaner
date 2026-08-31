/** 늦게 resolve된 listener도 dispose 이후 즉시 해제하는 수명주기 그룹이다. */
export function createAsyncListenerGroup() {
    let disposed = false;
    const disposers = new Set();
    return {
        add(disposerPromise) {
            return Promise.resolve(disposerPromise).then((disposer) => {
                if (disposed) disposer?.();
                else if (typeof disposer === "function") disposers.add(disposer);
            });
        },
        dispose() {
            if (disposed) return;
            disposed = true;
            for (const disposer of disposers) disposer();
            disposers.clear();
        },
        activeCount() {
            return disposers.size;
        },
    };
}
