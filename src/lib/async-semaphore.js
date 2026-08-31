export function createAsyncSemaphore(limit) {
  const max = Math.max(1, Math.floor(limit));
  const queue = [];
  let active = 0;

  function drain() {
    while (active < max && queue.length) {
      const item = queue.shift();
      if (!item.shouldRun()) {
        item.reject(new Error("ASYNC_TASK_CANCELLED"));
        continue;
      }
      active += 1;
      Promise.resolve()
        .then(item.task)
        .then(item.resolve, item.reject)
        .finally(() => {
          active -= 1;
          drain();
        });
    }
  }

  return {
    run(task, shouldRun = () => true) {
      return new Promise((resolve, reject) => {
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
