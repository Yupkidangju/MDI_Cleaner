function exactKey(file) {
  if (!file?.exactVerified || !file.contentHash) return "";
  return `${file.sizeBytes}:${file.contentHash}`;
}

function modifiedValue(file) {
  try {
    return BigInt(file.modifiedTicks || "0");
  } catch {
    return 0n;
  }
}

/**
 * 전체 내용과 현재 identity가 검증된 exact 집합에서 보존본 한 개를 제외한다.
 * 유사도 groupId는 표시 목적일 뿐 파괴적 선택의 근거로 사용하지 않는다.
 */
export function selectVerifiedDuplicates(files) {
  const groups = new Map();
  for (const file of files || []) {
    const key = exactKey(file);
    if (!key) continue;
    const group = groups.get(key) || [];
    group.push(file);
    groups.set(key, group);
  }

  const selected = new Set();
  for (const group of groups.values()) {
    if (group.length < 2) continue;
    let keeper = group[0];
    for (const candidate of group.slice(1)) {
      const candidateTime = modifiedValue(candidate);
      const keeperTime = modifiedValue(keeper);
      if (
        candidateTime > keeperTime
        || (candidateTime === keeperTime
          && String(candidate.path || candidate.id) < String(keeper.path || keeper.id))
      ) {
        keeper = candidate;
      }
    }
    for (const file of group) {
      if (file.id !== keeper.id) selected.add(file.id);
    }
  }
  return selected;
}
