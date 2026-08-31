# 4차 감사 수정 계약

- 작성일: 2026-08-18
- 기준: `docs/audit/audit_report_4.md`
- 상태: 구현 기준 확정

## 1. copy/move 작업 계약

```typescript
interface FileOperationRequest {
  jobId: string;
  sources: string[];
  destDir: string;
  onConflict: 'ask' | 'auto_rename' | 'skip';
}

interface FileOpProgress {
  jobId: string;
  currentName: string;
  bytesDone: number;
  totalBytes: number;
  operation: 'copy' | 'move';
}
```

- `cancel_file_op(jobId)`는 지정 job만 취소한다.
- 사전 용량 열거, 파일 청크, 디렉터리 재귀 모두 같은 job 취소 상태를 확인한다.
- 시작·중간·완료 event는 반드시 같은 `jobId`를 포함한다.
- 한 job의 reset·cancel·finish는 다른 job 상태를 변경하지 않는다.
- 진행 UI는 해당 `FilePane` 내부에만 표시하고 반대 패널을 차단하지 않는다.
- 컨텍스트 메뉴의 반대 패널 복사·이동은 각 패널의 `oppositePath`를 사용해 독립 job을 시작한다.

## 2. listener 수명주기

- `FileOpProgress`는 컴포넌트 mount 동안 세 event listener를 한 번만 등록한다.
- listener promise가 unmount 뒤 resolve되면 disposer를 즉시 호출한다.
- `file-op-progress`, `archive-progress`, `archive-enumeration-progress`는 현재 job ID와 일치할 때만 상태를 변경한다.

## 3. 키보드·접근성

- 파일 목록·갤러리는 `listbox/option`, 폴더 트리는 `tree/treeitem`, 컨텍스트 메뉴는 `menu/menuitem` semantics를 사용한다.
- `Tab`으로 진입하고 Arrow로 항목 간 이동하며 Space로 선택, Enter로 열기·실행한다.
- 선택 상태는 `aria-selected`, 펼침 상태는 `aria-expanded`로 노출한다.
- focus-visible은 기존 accent token을 사용한 outline으로 표시한다.

## 4. WebView 파일 scope

- `AR-001`은 인간 승인이 아니라 기술적 완화로 닫는다.
- main WebView 파일 IPC는 `%USERPROFILE%` canonical root 아래만 허용한다.
- 존재 경로는 canonical target, 생성 경로는 canonical parent 기준으로 검사한다.
- 드라이브 루트는 `get_system_paths`에서 제거한다.
- debug 빌드만 Tauri E2E fixture를 위해 compile-time development workspace를 추가 허용하며 release 빌드에는 포함하지 않는다.
- canonical Windows 경로는 보안 판정에만 사용하며 WebView에는 `\\?\`를 제거한 일반 DOS/UNC 경로를 반환한다.
- CLI 직접 실행은 WebView IPC가 아니므로 scope 제한 대상이 아니다.
- 향후 전체 드라이브가 필요하면 OS 폴더 선택과 비위조 세션 grant 계약을 별도 설계한다.

## 5. 재감사 기준

- 좌우 job 동시 진행 후 한쪽 취소가 다른 job에 영향 없음
- listener promise 지연 후 dispose callback 정확히 1회
- 실제 브라우저 접근성 tree에 option/treeitem/menuitem 노출
- Tab/Arrow/Space/Enter 행동 검증
- `%USERPROFILE%` 내부 허용, `C:\Windows`와 다른 드라이브 거부
- 실제 Tauri 기본 IPC와 home-scoped 탐색 확인
