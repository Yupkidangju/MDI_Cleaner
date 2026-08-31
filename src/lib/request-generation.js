/** 비동기 응답이 현재 선택 세대에 속하는지 판정하는 작은 상태 객체다. */
export function createRequestGeneration() {
    let generation = 0;
    return {
        begin() {
            generation += 1;
            return generation;
        },
        invalidate() {
            generation += 1;
        },
        isCurrent(requestGeneration, requestPath, selectedPath) {
            return requestGeneration === generation && requestPath === selectedPath;
        },
    };
}
