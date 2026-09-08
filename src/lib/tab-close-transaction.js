export async function closeTabTransaction({ tabId, registry, cancelJob, timeoutMs = 15_000 }) {
  const jobs = registry.requestTabClose(tabId);
  const deadline = Date.now() + timeoutMs;
  let timer;
  try {
    await Promise.race([
      Promise.all(jobs.map((job) => cancelJob(job))),
      new Promise((_, reject) => {
        timer = setTimeout(() => reject(new Error(`JOB_CANCEL_ACK_TIMEOUT: ${tabId}`)), timeoutMs);
      }),
    ]);
  } catch (error) {
    for (const job of jobs) registry.markCancelFailed(job.jobId, error);
    registry.releaseTabClose(tabId);
    throw error;
  } finally {
    clearTimeout(timer);
  }
  let terminals;
  try {
    terminals = await Promise.all(jobs.map((job) => registry.waitForTerminal(job.jobId, Math.max(0, deadline - Date.now()))));
  } catch (error) {
    for (const job of jobs) registry.markCancelFailed(job.jobId, error);
    registry.releaseTabClose(tabId);
    throw error;
  }
  const notCancelled = terminals.find((terminal) => terminal.status !== "cancelled");
  if (notCancelled) {
    const error = new Error(`JOB_NOT_CANCELLED: ${notCancelled.jobId}:${notCancelled.status}`);
    registry.markCancelFailed(notCancelled.jobId, error);
    registry.releaseTabClose(tabId);
    throw error;
  }
  registry.detachTab(tabId);
  return terminals;
}
