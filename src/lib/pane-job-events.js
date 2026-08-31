import { cmd, listen } from "./tauri.js";
import { paneJobRegistry } from "./pane-job-registry.js";
import { closeTabTransaction } from "./tab-close-transaction.js";

let started = false;

export function connectPaneJobEvents() {
  if (started) return;
  started = true;
  const connect = (eventName) => listen(eventName, (event) => {
    const payload = event.payload;
    if (payload?.jobId) paneJobRegistry.updateProgress(payload.jobId, payload);
  }).catch(() => { started = false; });
  connect("file-op-progress");
  connect("archive-progress");
  connect("archive-enumeration-progress");
}

export async function cancelTabJobsAndWait(tabId, timeoutMs = 15_000) {
  return closeTabTransaction({
    tabId,
    registry: paneJobRegistry,
    timeoutMs,
    cancelJob: (snapshot) => {
      const command = snapshot.type === "archive" ? "cancel_archive_job" : "cancel_file_op";
      return cmd(command, { jobId: snapshot.jobId });
    },
  });
}
