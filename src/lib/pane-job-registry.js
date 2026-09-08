export function createPaneJobRegistry(maxJobs = 8, options = {}) {
  const jobsByOwner = new Map();
  const jobsById = new Map();
  const subscribers = new Map();
  const closingTabs = new Set();
  const maxTerminal = options.maxTerminal ?? 64;
  const terminalTtlMs = options.terminalTtlMs ?? 10 * 60 * 1000;
  const now = options.now ?? (() => Date.now());
  const notify = (jobId) => {
    const snapshot = jobsById.get(jobId) || null;
    for (const subscriber of subscribers.get(jobId) || []) subscriber(snapshot);
  };
  const isActive = (job) => job && ["running", "cancelling", "cancel_failed"].includes(job.status);
  const isTerminal = (job) => job && ["completed", "cancelled", "failed"].includes(job.status);
  const prune = () => {
    const cutoff = now() - terminalTtlMs;
    const terminals = [...jobsById.values()].filter((job) => !isActive(job));
    for (const job of terminals.filter((job) => job.terminalAt < cutoff)) {
      jobsById.delete(job.jobId);
      if (jobsByOwner.get(job.ownerKey)?.jobId === job.jobId) jobsByOwner.delete(job.ownerKey);
      subscribers.delete(job.jobId);
    }
    while ([...jobsById.values()].filter((job) => !isActive(job)).length > maxTerminal) {
      const oldest = [...jobsById.values()].find((job) => !isActive(job));
      if (!oldest) break;
      jobsById.delete(oldest.jobId);
      if (jobsByOwner.get(oldest.ownerKey)?.jobId === oldest.jobId) jobsByOwner.delete(oldest.ownerKey);
      subscribers.delete(oldest.jobId);
    }
  };
  const finishTerminal = (jobId, status, terminal) => {
    const current = jobsById.get(jobId);
    if (!current) return false;
    if (isTerminal(current)) return true;
    const next = { ...current, ...terminal, errors: terminal.errors || [], status, cancelling: false, terminalAt: now() };
    jobsByOwner.set(current.ownerKey, next);
    jobsById.set(jobId, next);
    notify(jobId);
    prune();
    return true;
  };
  return {
    start(ownerKey, jobId, type = "file") {
      const current = jobsByOwner.get(ownerKey);
      prune();
      const tabId = ownerKey?.slice(0, ownerKey.lastIndexOf(":"));
      if (!ownerKey || !jobId || closingTabs.has(tabId) || isActive(current) || jobsById.has(jobId)) return false;
      if ([...jobsByOwner.values()].filter(isActive).length >= maxJobs) return false;
      const snapshot = { ownerKey, jobId, type, status: "running", cancelling: false, progress: null, errors: [] };
      jobsByOwner.set(ownerKey, snapshot);
      jobsById.set(jobId, snapshot);
      notify(jobId);
      return true;
    },
    updateProgress(jobId, progress) {
      const current = jobsById.get(jobId);
      if (!current) return false;
      const next = { ...current, progress };
      jobsById.set(jobId, next);
      if (jobsByOwner.get(current.ownerKey)?.jobId === jobId) jobsByOwner.set(current.ownerKey, next);
      notify(jobId);
      return true;
    },
    finishOwner(ownerKey, jobId, terminal = {}) {
      const current = jobsByOwner.get(ownerKey);
      if (current?.jobId !== jobId) return false;
      if (terminal.cancelled) return this.finishCancelled(jobId, terminal);
      if (terminal.failed || terminal.errors?.length) return this.finishFailed(jobId, terminal);
      return this.finishSuccess(jobId, terminal);
    },
    finishSuccess(jobId, terminal = {}) {
      return finishTerminal(jobId, "completed", terminal);
    },
    finishCancelled(jobId, terminal = {}) {
      return finishTerminal(jobId, "cancelled", { ...terminal, cancelled: true });
    },
    finishFailed(jobId, terminal = {}) {
      return finishTerminal(jobId, "failed", { ...terminal, failed: true });
    },
    finishByJob(jobId, terminal = {}) {
      if (terminal.cancelled) return this.finishCancelled(jobId, terminal);
      if (terminal.failed || terminal.errors?.length) return this.finishFailed(jobId, terminal);
      return this.finishSuccess(jobId, terminal);
    },
    requestCancel(jobId) {
      const current = jobsById.get(jobId);
      if (!current) return false;
      if (isTerminal(current)) return true;
      const next = { ...current, status: "cancelling", cancelling: true, cancelError: "" };
      jobsByOwner.set(current.ownerKey, next);
      jobsById.set(jobId, next);
      notify(jobId);
      return true;
    },
    markCancelFailed(jobId, error) {
      const current = jobsById.get(jobId);
      if (!current || isTerminal(current)) return false;
      const next = { ...current, status: "cancel_failed", cancelling: false, cancelError: String(error), errors: [...(current.errors || []), String(error)] };
      jobsByOwner.set(current.ownerKey, next);
      jobsById.set(jobId, next);
      notify(jobId);
      return true;
    },
    requestTabClose(tabId) {
      closingTabs.add(tabId);
      const jobs = ["left", "right"]
        .map((side) => jobsByOwner.get(`${tabId}:${side}`))
        .filter(isActive);
      for (const job of jobs) this.requestCancel(job.jobId);
      return jobs;
    },
    detachTab(tabId) {
      if (["left", "right"].some((side) => isActive(jobsByOwner.get(`${tabId}:${side}`)))) {
        throw new Error(`JOB_ACTIVE_AT_DETACH: ${tabId}`);
      }
      for (const side of ["left", "right"]) {
        const ownerKey = `${tabId}:${side}`;
        const job = jobsByOwner.get(ownerKey);
        jobsByOwner.delete(ownerKey);
        if (job) {
          jobsById.delete(job.jobId);
          subscribers.delete(job.jobId);
        }
      }
    },
    active(ownerKey) {
      prune();
      const job = jobsByOwner.get(ownerKey);
      return isActive(job) ? job.jobId : "";
    },
    snapshotOwner(ownerKey) { prune(); return jobsByOwner.get(ownerKey) || null; },
    releaseTabClose(tabId) { closingTabs.delete(tabId); },
    blockTabAdmission(tabId) { closingTabs.add(tabId); },
    snapshotJob(jobId) { prune(); return jobsById.get(jobId) || null; },
    waitForTerminal(jobId, timeoutMs = 15_000) {
      prune();
      const current = jobsById.get(jobId);
      if (isTerminal(current)) return Promise.resolve(current);
      return new Promise((resolve, reject) => {
        let unsubscribe = () => {};
        const timer = setTimeout(() => { unsubscribe(); reject(new Error(`JOB_TERMINAL_TIMEOUT: ${jobId}`)); }, timeoutMs);
        unsubscribe = this.subscribeJob(jobId, (snapshot) => {
          if (!isTerminal(snapshot)) return;
          clearTimeout(timer);
          unsubscribe();
          resolve(snapshot);
        });
      });
    },
    subscribeJob(jobId, subscriber) {
      prune();
      if (!subscribers.has(jobId)) subscribers.set(jobId, new Set());
      subscribers.get(jobId).add(subscriber);
      subscriber(jobsById.get(jobId) || null);
      return () => {
        const set = subscribers.get(jobId);
        set?.delete(subscriber);
        if (set?.size === 0) subscribers.delete(jobId);
      };
    },
    stats() { prune(); return { jobs: jobsById.size, owners: jobsByOwner.size, subscribers: [...subscribers.values()].reduce((sum, set) => sum + set.size, 0) }; },
    size() { return [...jobsByOwner.values()].filter(isActive).length; },
  };
}

export const paneJobRegistry = createPaneJobRegistry(8);
