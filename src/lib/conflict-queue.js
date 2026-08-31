export function createConflictQueue() {
  const items = [];
  return {
    enqueue(conflict) {
      if (!conflict?.jobId || !conflict?.conflictId) return false;
      items.push(conflict);
      return true;
    },
    current() {
      return items[0] || null;
    },
    resolve(identity) {
      const current = items[0];
      if (
        !current
        || current.jobId !== identity?.jobId
        || current.conflictId !== identity?.conflictId
      ) return false;
      items.shift();
      return true;
    },
    discardJob(jobId) {
      const kept = items.filter((item) => item.jobId !== jobId);
      const removed = items.length - kept.length;
      items.splice(0, items.length, ...kept);
      return removed;
    },
    size() {
      return items.length;
    },
  };
}
