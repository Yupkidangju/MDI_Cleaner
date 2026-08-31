let sequence = 0;

/** copy/move 호출과 진행 이벤트를 연결하는 충돌 가능성이 낮은 세션 ID를 만든다. */
export function createFileOperationJobId(operation, owner = "ui") {
    sequence += 1;
    return `file-${operation}-${owner}-${Date.now()}-${sequence}`;
}
