function operationPathKey(path) {
  return String(path || "").replaceAll("/", "\\").toLowerCase();
}

/** 백엔드가 완료를 증명한 경로만 성공 집합으로 분리한다. */
export function partitionOperationPaths(requestedPaths, result) {
  const completedKeys = new Set(
    (result?.completedPaths || []).map(operationPathKey).filter(Boolean),
  );
  const completed = [];
  const remaining = [];

  for (const path of requestedPaths || []) {
    if (completedKeys.has(operationPathKey(path))) completed.push(path);
    else remaining.push(path);
  }

  return { completed, remaining };
}
