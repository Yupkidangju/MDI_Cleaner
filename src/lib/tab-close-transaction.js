export async function closeTabTransaction({ tabId, registry, cancelJob, timeoutMs = 15_000 }) {
  const jobs = registry.requestTabClose(tabId);
  try {
    await Promise.all(jobs.map((job) => cancelJob(job)));
  } catch (error) {
    for (const job of jobs) registry.markCancelFailed(job.jobId, error);
    throw error;
  }
  let terminals;
  try {
    terminals = await Promise.all(jobs.map((job) => registry.waitForTerminal(job.jobId, timeoutMs)));
  } catch (error) {
    for (const job of jobs) registry.markCancelFailed(job.jobId, error);
    throw error;
  }
  const notCancelled = terminals.find((terminal) => terminal.status !== "cancelled");
  if (notCancelled) {
    const error = new Error(`JOB_NOT_CANCELLED: ${notCancelled.jobId}:${notCancelled.status}`);
    registry.markCancelFailed(notCancelled.jobId, error);
    throw error;
  }
  registry.detachTab(tabId);
  return terminals;
}
