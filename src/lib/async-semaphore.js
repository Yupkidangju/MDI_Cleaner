export function createAsyncSemaphore(limit, maxPending = 64) {
  const max = Math.max(1, Math.floor(limit));
  const queue = [];
  let active = 0;
  function prune() {
    for (let index = queue.length - 1; index >= 0; index--) {
      if (!queue[index].shouldRun()) queue.splice(index, 1)[0].reject(new Error("ASYNC_TASK_CANCELLED"));
    }
  }

  function drain() {
    while (active < max && queue.length) {
      const item = queue.shift();
      if (!item.shouldRun()) {
        item.reject(new Error("ASYNC_TASK_CANCELLED"));
        continue;
      }
      active += 1;
      Promise.resolve()
        .then(() => {
          if (!item.shouldRun()) throw new Error("ASYNC_TASK_CANCELLED");
          return item.task();
        })
        .then(item.resolve, item.reject)
        .finally(() => {
          active -= 1;
          drain();
        });
    }
  }

  return {
    prune,
    run(task, shouldRun = () => true) {
      return new Promise((resolve, reject) => {
        prune();
        if (queue.length >= maxPending) { reject(new Error("ASYNC_QUEUE_FULL")); return; }
        queue.push({ task, shouldRun, resolve, reject });
        drain();
      });
    },
    stats() {
      return { active, queued: queue.length, limit: max };
    },
  };
}

export const thumbnailDecodeSemaphore = createAsyncSemaphore(4);
