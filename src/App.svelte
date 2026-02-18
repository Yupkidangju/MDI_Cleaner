<!-- [v2.0.0] App.svelte — 루트 레이아웃 (Commander 스타일 듀얼 패널) -->
<script>
  import "./global.css";
  import MenuBar from "./components/MenuBar.svelte";
  import Ribbon from "./components/Ribbon.svelte";
  import FolderTree from "./components/FolderTree.svelte";
  import TabGroup from "./components/TabGroup.svelte";
  import StatusBar from "./components/StatusBar.svelte";
  import ToastContainer from "./components/ToastContainer.svelte";
  import ContextMenu from "./components/ContextMenu.svelte";
  import ConflictDialog from "./components/ConflictDialog.svelte";
  import { t } from "./lib/i18n.svelte.js";

  // [v2.0.0] 전역 앱 상태 — Svelte 5 Runes
  // 활성 패널: 트리 클릭 시 어느 패널에 반영할지 결정
  let activePane = $state("left");

  // 탭 목록: 각 탭은 독립적인 좌/우 패널 경로를 가짐
  let tabs = $state([
    {
      id: "tab-1",
      leftPath: "",
      rightPath: "",
      leftView: "files", // 'files' | 'grouping'
      rightView: "files",
      leftFiles: [],
      rightFiles: [],
      leftSelected: new Set(),
      rightSelected: new Set(),
    },
  ]);
  let activeTabId = $state("tab-1");

  // 현재 활성 탭 데이터
  let activeTab = $derived(tabs.find((t) => t.id === activeTabId) || tabs[0]);

  // 트리에서 폴더를 선택했을 때 활성 패널에 반영
  // [v2.0.0] 불변 업데이트: $derived → bind: 체인의 반응성 보장
  function onTreeSelect(newPath) {
    tabs = tabs.map((tab) => {
      if (tab.id !== activeTabId) return tab;
      if (activePane === "left") {
        return { ...tab, leftPath: newPath };
      } else {
        return { ...tab, rightPath: newPath };
      }
    });
  }

  // 패널 클릭 시 활성 패널 변경
  function onPaneActivate(side) {
    activePane = side;
  }

  // 새 탭 추가
  function addTab() {
    const id = "tab-" + Date.now();
    tabs = [
      ...tabs,
      {
        id,
        leftPath: "",
        rightPath: "",
        leftView: "files",
        rightView: "files",
        leftFiles: [],
        rightFiles: [],
        leftSelected: new Set(),
        rightSelected: new Set(),
      },
    ];
    activeTabId = id;
  }

  // 탭 닫기
  function closeTab(id) {
    if (tabs.length <= 1) return; // 최소 1개 탭 유지
    tabs = tabs.filter((t) => t.id !== id);
    if (activeTabId === id) {
      activeTabId = tabs[0].id;
    }
  }

  // [v2.0.0] 패널 내부 네비게이션 콜백 (폴더 더블클릭, 주소바 이동, 뒤로/앞으로)
  function onNavigate(side, newPath) {
    tabs = tabs.map((tab) => {
      if (tab.id !== activeTabId) return tab;
      if (side === "left") {
        return { ...tab, leftPath: newPath };
      } else {
        return { ...tab, rightPath: newPath };
      }
    });
  }

  // 리본 리사이저용 트리 너비
  let treeWidth = $state(220);

  // [v2.0.0-alpha.3] 패널 내 유사도 스캔 뷰 상태
  // scanSide: null(비활성) | "left" | "right" — 어느 패널이 스캔 뷰인지
  let scanSide = $state(null);
  let scanPath = $state("");

  // [v2.0.0-alpha.3] 스캔 시작
  // 1순위: 컨텍스트 메뉴에서 targetPath가 명시된 경우
  // 2순위: 활성 패널의 현재 경로
  function startScan(targetPath, targetSide) {
    if (targetPath) {
      // 컨텍스트 메뉴에서 호출 — 명시적 경로 사용
      scanPath = targetPath;
      scanSide = targetSide || activePane;
      return;
    }

    // Ribbon / 단축키에서 호출 — 활성 패널 경로 사용
    const p = activePane === "left" ? activeTab.leftPath : activeTab.rightPath;
    if (!p) {
      window.__mdi_toast?.("먼저 폴더를 선택하세요", "warn", 2000);
      return;
    }
    scanPath = p;
    scanSide = activePane;
  }

  // 스캔 뷰 닫기 — 해당 패널을 파일 뷰로 복귀
  function closeScan() {
    scanSide = null;
    scanPath = "";
  }

  // 반대쪽 패널 경로 (스캔 뷰에서 복사/이동 대상)
  let oppositePath = $derived(
    scanSide === "left" ? activeTab.rightPath : activeTab.leftPath,
  );

  // 전역 등록 — Ribbon에서 호출 가능
  $effect(() => {
    window.__mdi_startScan = startScan;
  });
</script>

<div class="app-shell">
  <!-- 메뉴바 -->
  <MenuBar />

  <!-- 리본 -->
  <Ribbon {activePane} {activeTab} />

  <!-- 메인 영역: 트리 + 듀얼 패널 -->
  <div class="main-area">
    <!-- 좌측 트리 사이드바 -->
    <div class="tree-sidebar" style="width: {treeWidth}px">
      <FolderTree onSelect={onTreeSelect} {activePane} />
    </div>

    <!-- 리사이저 -->
    <div
      class="tree-resizer"
      onmousedown={(e) => {
        const startX = e.clientX;
        const startW = treeWidth;
        const onMove = (ev) => {
          treeWidth = Math.max(
            150,
            Math.min(400, startW + ev.clientX - startX),
          );
        };
        const onUp = () => {
          window.removeEventListener("mousemove", onMove);
          window.removeEventListener("mouseup", onUp);
        };
        window.addEventListener("mousemove", onMove);
        window.addEventListener("mouseup", onUp);
      }}
    ></div>

    <!-- 우측 탭 + 듀얼 패널 영역 -->
    <div class="content-area">
      <TabGroup
        {tabs}
        {activeTabId}
        {activePane}
        onTabSelect={(id) => (activeTabId = id)}
        onTabClose={closeTab}
        onTabAdd={addTab}
        {onPaneActivate}
        {onNavigate}
        {scanSide}
        {scanPath}
        {oppositePath}
        onCloseScan={closeScan}
      />
    </div>
  </div>

  <!-- 상태바 -->
  <StatusBar {activeTab} {activePane} />

  <!-- 글로벌 오버레이 컴포넌트 -->
  <ToastContainer />
  <ContextMenu />
  <ConflictDialog />
</div>

<style>
  /* [v2.0.0] 앱 셸 레이아웃 — 명도대비 5:4:1 */
  .app-shell {
    display: flex;
    flex-direction: column;
    height: 100vh;
    overflow: hidden;
  }

  .main-area {
    flex: 1;
    display: flex;
    overflow: hidden;
    border-top: 1px solid var(--border-subtle);
  }

  .tree-sidebar {
    flex-shrink: 0;
    overflow-y: auto;
    overflow-x: hidden;
    background: var(--bg-surface);
    border-right: 1px solid var(--border-subtle);
  }

  .tree-resizer {
    width: 4px;
    cursor: col-resize;
    background: transparent;
    flex-shrink: 0;
  }
  .tree-resizer:hover {
    background: var(--accent-dim);
  }

  .content-area {
    flex: 1;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    min-width: 0;
  }
</style>
