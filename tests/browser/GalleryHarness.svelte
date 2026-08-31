<script>
  import GalleryView from "../../src/components/GalleryView.svelte";
  import { onMount } from "svelte";

  let selected = new Set();
  let opened = "없음";
  let performanceResult = "측정 중";

  const files = Array.from({ length: 100_000 }, (_, index) => ({
    name: `fixture-${String(index).padStart(6, "0")}.txt`,
    path: `C:\\fixture\\fixture-${index}.txt`,
    isDir: false,
    size: index + 1,
    modifiedNanos: String(index),
  }));

  function selectItem(file) {
    selected = new Set([file.path]);
  }

  function openItem(file) {
    opened = file.path;
  }

  onMount(() => {
    if (new URLSearchParams(location.search).get("perf") !== "1") {
      performanceResult = "미실행";
      return;
    }
    const galleries = [...document.querySelectorAll(".gallery-view")];
    const startedAt = performance.now();
    let frames = 0;

    function sample(now) {
      frames += 1;
      const progress = Math.min(1, (now - startedAt) / 2000);
      for (const gallery of galleries) {
        gallery.scrollTop = progress * Math.max(0, gallery.scrollHeight - gallery.clientHeight);
      }
      if (progress < 1) {
        requestAnimationFrame(sample);
        return;
      }

      const elapsedSeconds = (now - startedAt) / 1000;
      const heapMiB = performance.memory
        ? (performance.memory.usedJSHeapSize / 1024 / 1024).toFixed(1)
        : "미지원";
      performanceResult = `FPS ${(frames / elapsedSeconds).toFixed(1)} · heap ${heapMiB} MiB · DOM ${document.getElementsByTagName("*").length}`;
    }

    requestAnimationFrame(sample);
  });
</script>

<main>
  <h1>100k × 2 Gallery Harness</h1>
  <output aria-live="polite">선택 {selected.size}개 · 열기 {opened}</output>
  <output data-testid="performance-result">{performanceResult}</output>
  <div class="panes">
    <section aria-label="Left 100k gallery"><GalleryView {files} selectedIds={selected} onItemClick={selectItem} onItemDblClick={openItem} /></section>
    <section aria-label="Right 100k gallery"><GalleryView {files} selectedIds={selected} onItemClick={selectItem} onItemDblClick={openItem} /></section>
  </div>
</main>

<style>
  :global(body) { margin: 0; background: var(--bg-base); color: var(--text-primary); }
  main { height: 100vh; display: flex; flex-direction: column; }
  h1 { margin: 0; padding: 8px 12px; font-size: 14px; }
  output { padding: 0 12px 8px; font-size: 12px; }
  .panes { min-height: 0; flex: 1; display: grid; grid-template-columns: 1fr 1fr; gap: 4px; }
  section { min-width: 0; min-height: 0; display: flex; border: 1px solid var(--border-subtle); }
</style>
