<p align="center">
  <img src="https://img.shields.io/badge/version-1.1.0-blue?style=for-the-badge" alt="Version">
  <img src="https://img.shields.io/badge/license-Apache%202.0-green?style=for-the-badge" alt="License">
  <img src="https://img.shields.io/badge/platform-Windows%20x64-0078D6?style=for-the-badge&logo=windows" alt="Platform">
  <img src="https://img.shields.io/badge/built%20with-Rust%20%2B%20Tauri%20v2-orange?style=for-the-badge&logo=rust" alt="Built with">
</p>

<h1 align="center">🧹 MDI Cleaner</h1>
<h3 align="center">Massive Data Intelligence Cleaner</h3>

<p align="center">
  <strong>수만~수십만 개의 파일에서 유사·중복 파일을 지능적으로 찾아내는 초고속 데스크톱 앱</strong><br>
  <em>AI-powered similarity detection for massive file collections</em>
</p>

<p align="center">
  <a href="#한국어">한국어</a> •
  <a href="#english">English</a> •
  <a href="#日本語">日本語</a> •
  <a href="#繁體中文">繁體中文</a> •
  <a href="#简体中文">简体中文</a>
</p>

---

# 한국어

## 💡 왜 MDI Cleaner인가?

수년간 축적된 파일들 — 다운로드 폴더, 백업 드라이브, NAS. 비슷한 이름의 파일이 수만 개씩 쌓여 있지만, 어떤 게 원본이고 어떤 게 사본인지 알 수 없습니다.

기존 중복 제거 도구는 **완전히 동일한 파일 (해시 일치)** 만 찾습니다. 하지만 실제로 디스크를 낭비하는 건 **"거의 같은" 파일들** — `영화_최종.mp4`, `영화_최종_v2.mp4`, `영화_최종_진짜최종.mp4` 같은 것들입니다.

**MDI Cleaner**는 파일명의 **의미적 유사도**를 분석하여 이런 파일들을 자동으로 그룹화합니다.

## ✨ 핵심 기능

### 🧠 지능형 유사도 분석
- **Jaccard 유사도 알고리즘** — 파일명을 토큰화하여 의미 단위로 비교
- **Inverted Index 최적화** — 공통 토큰이 있는 파일만 비교하여 O(n²) 회피
- **Levenshtein 보조 검증** — 오타·띄어쓰기 차이까지 감지
- **XXH3 전체 내용 해시** — 파일 전체를 스트리밍 해싱한 뒤에만 exact 중복으로 확정

### ⚡ 극한의 성능
- **Rayon 병렬 처리** — 모든 CPU 코어를 활용한 멀티스레드 스캔
- **가상 스크롤** — 10만+ 파일도 60fps로 부드러운 리스트 렌더링
- **O(1) 인덱스 조회** — Map 기반 파일 조회로 대규모 데이터 즉응
- **그룹맵 캐시** — 반복 연산 제거

### 🎯 스마트 자동 선택
- 전체 내용 hash와 현재 file identity가 같은 **검증된 exact 그룹**에서 최신 파일 1개를 자동 보존
- heuristic 유사 그룹은 자동 삭제 후보에 넣지 않고 사용자가 직접 비교
- **절약 가능 용량** 실시간 표시

### 🛡️ 안전 삭제
- Windows 휴지통으로 삭제 — 실수해도 복구 가능
- 앱 내 Undo는 제공하지 않으며 복원은 Windows 휴지통에서 수동으로 수행

### 🖥️ 프리미엄 UI/UX
- **다크 테마** 글래스모피즘 디자인
- **5개 국어** 지원 (한/영/일/중번/중간)
- **파일 미리보기** 패널 — 이미지 즉시 표시
- **다중 정렬** (유사도/절약량/파일수/이름)
- **다중 필터** (파일 유형 + 크기 범위)
- **Windows 탐색기 스타일** 선택 (Click, Ctrl+Click, Shift+Click, Checkbox)
- 우클릭 **컨텍스트 메뉴**

## 📊 성능 목표(재검증 중)

| 검증 | 2026-08-31 관측값 | 판정 |
|---------|----------|------------|
| 실제 브라우저 100k × 2 Gallery | 60.5 FPS, heap 68.4 MiB, DOM 264 | UI 예산 통과 |
| offscreen keyboard | Home index 0 → End index 99,999 | 통과 |
| 실제 파일 100k 전체 hash scan | 17.266초, peak 445.9 MiB | 25초 기준 통과 |

> 실제 디스크 수치는 NTFS의 1바이트 파일 100,000개·공통 token fixture 결과다. 저장장치·파일 크기·이름 분포가 달라지면 결과도 달라질 수 있다.

## 🚀 설치 및 사용법

### 방법 1: 포터블 (설치 불필요)
1. [Releases](../../releases) 페이지에서 `MDI_Cleaner_Portable.exe` 다운로드
2. 더블클릭으로 바로 실행
3. 포터블 파일은 설치 과정이 없는 raw 실행 파일이며 Microsoft Edge WebView2 Runtime이 필요합니다.

### 방법 2: 설치본
1. [Releases](../../releases) 페이지에서 `MDI_Cleaner_x64-setup.exe` 다운로드
2. 설치 마법사 진행

### 방법 3: 소스에서 빌드
```bash
# 사전 요구사항: Rust, Node.js, npm
git clone https://github.com/Yupkidangju/MDI_Cleaner.git
cd mdi-cleaner
npm install
powershell -File build.ps1 -Type portable
```

## 📖 사용 가이드

1. **폴더 선택** — 좌측 트리에서 정리할 폴더 선택 또는 경로 직접 입력
2. **스캔 실행** — `스캔` 버튼 클릭. 실시간 진행률 표시
3. **결과 확인** — 유사도 점수별로 그룹화된 파일 목록 검토
4. **자동 선택** — 검증된 exact 중복만 `자동 선택` 버튼으로 일괄 선택
5. **수동 조정** — 체크박스로 개별 파일 선택/해제 (스크롤해도 유지!)
6. **안전 삭제** — `삭제` 버튼 → 확인 → 휴지통으로 이동
7. **복원** — 실수했다면 Windows 휴지통을 열어 수동 복원

## 🤝 예상 효과

- 💾 **디스크 공간 회복** — 일반적으로 20~60% 중복 발견
- ⏱️ **시간 절약** — 수동 정리 대비 100배 이상 빠름
- 🧘 **정신 건강** — 깔끔하게 정리된 드라이브의 쾌감

## 🔧 기술 스택

| 구성요소 | 기술 |
|---------|------|
| 백엔드 | Rust (Stable), Tauri v2 |
| 프론트엔드 | Svelte 5 + Vanilla CSS |
| 병렬 처리 | rayon |
| 해싱 | xxhash-rust (XXH3_128) |
| 파일 탐색 | std::fs no-follow 순회 + rayon 해싱 |
| 안전 삭제 | trash (Windows 휴지통 API) |
| 아카이브 | zip (ZIP/JAR/APK 내용 표시) |

## 🏗️ 알고리즘 상세

```
[파일명] → [전처리] → [토큰화] → [Inverted Index] → [Jaccard 유사도] → [그룹화]
                                                           ↓
                                                   [Levenshtein 보조]
                                                           ↓
                                                    [XXH3 해시 검증]
```

**Jaccard Score = |A ∩ B| / |A ∪ B|** (임계값: 0.8)

예시: `작가A_시리즈_01.mp4` vs `작가A_시리즈_02.mp4`
- 토큰 A: `{작가a, 시리즈, 01}`
- 토큰 B: `{작가a, 시리즈, 02}`
- 교집합: `{작가a, 시리즈}` = 2
- 합집합: `{작가a, 시리즈, 01, 02}` = 4
- **Score = 2/4 = 0.50** (임계값 미달 → 별도 그룹)

---

## 문제 해결: 탭별 유사도 분석 결과 화면

현재 확정된 Phase 3A 로드맵은 MDI 탭 구조에서 유사도 분석 화면이 전역 상태로 고정되는 문제를 해결하기 위한 기준이다. 한 탭의 왼쪽 또는 오른쪽 패널에서 유사도 분석 결과가 표시된 뒤 새 탭을 만들거나 다른 탭을 선택했을 때 화면이 바뀌지 않는 것처럼 보인다면, 원인은 `scanSide`, `scanPath` 같은 루트 전역 스캔 상태가 활성 탭과 무관하게 `ScanView` 렌더링을 가로채는 구조다.

해결 기준은 각 탭의 `leftScan`과 `rightScan` 안에 `ScanSessionState`를 두고, 모든 진행률·결과·취소 이벤트를 `scanId`, `tabId`, `side`로 필터링하는 것이다. 구현 완료 검증은 “Tab A 스캔 결과 유지 → Tab B 생성/선택 → Tab B 독립 파일 패널 표시 → Tab B 스캔/취소 → Tab A 결과 유지” 순서로 수행한다.


# English

## 💡 Why MDI Cleaner?

Years of accumulated files — download folders, backup drives, NAS storage. Tens of thousands of similarly-named files piled up, but you can't tell which is the original and which is the copy.

Traditional deduplication tools only find **exactly identical files** (hash match). But what actually wastes your disk space are the **"almost identical" files** — `movie_final.mp4`, `movie_final_v2.mp4`, `movie_final_REAL_final.mp4`.

**MDI Cleaner** analyzes the **semantic similarity** of filenames to automatically group these files together.

## ✨ Key Features

### 🧠 Intelligent Similarity Analysis
- **Jaccard Similarity Algorithm** — Tokenizes filenames for semantic comparison
- **Inverted Index Optimization** — Only compares files sharing common tokens, avoiding O(n²)
- **Levenshtein Secondary Verification** — Catches typos and spacing differences
- **XXH3 Full-Content Hash** — Streams the complete file before an exact duplicate can be confirmed

### ⚡ Extreme Performance
- **Rayon Parallel Processing** — Multi-threaded scanning utilizing all CPU cores
- **Virtual Scrolling** — Smooth 60fps list rendering even with 100K+ files
- **O(1) Index Lookup** — Map-based file lookup for instant response on massive datasets
- **Group Map Cache** — Eliminates redundant computation

### 🎯 Smart Auto-Selection
- Automatically preserves one newest file only inside **content- and identity-verified exact groups**
- Heuristic similarity groups require manual review and are never auto-selected for deletion
- **Recoverable space** displayed in real-time

### 🛡️ Safe Deletion
- Deletes to Windows Recycle Bin — recoverable if you make a mistake
- No in-app undo; restore manually from Windows Recycle Bin

### 🖥️ Premium UI/UX
- **Dark theme** glassmorphism design
- **5 languages** supported (KO/EN/JA/ZH-TW/ZH-CN)
- **File preview** panel — instant image display
- **Multiple sorting** options (similarity/savings/count/name)
- **Multiple filters** (file type + size range)
- **Windows Explorer-style** selection (Click, Ctrl+Click, Shift+Click, Checkbox)
- Right-click **context menu**

## 🚀 Installation & Usage

### Option 1: Portable (No Install Required)
1. Download `MDI_Cleaner_Portable.exe` from [Releases](../../releases)
2. Double-click to run immediately
3. The portable artifact is a raw executable without an installer and requires Microsoft Edge WebView2 Runtime.

### Option 2: Installer
1. Download `MDI_Cleaner_x64-setup.exe` from [Releases](../../releases)
2. Follow the installation wizard

### Option 3: Build from Source
```bash
# Prerequisites: Rust, Node.js, npm
git clone https://github.com/Yupkidangju/MDI_Cleaner.git
cd mdi-cleaner
npm install
powershell -File build.ps1 -Type portable
```

## 📖 Usage Guide

1. **Select folder** — Choose a folder from the tree or enter path directly
2. **Start scan** — Click `Scan`. Real-time progress display
3. **Review results** — Files grouped by similarity score
4. **Auto-select** — Batch-select only verified exact duplicates
5. **Fine-tune** — Toggle individual files via checkbox (persists through scrolling!)
6. **Safe delete** — Click `Delete` → Confirm → Moved to Recycle Bin
7. **Restore** — Restore mistakes manually from Windows Recycle Bin

## 🤝 Expected Benefits

- 💾 **Recover disk space** — Typically finds 20~60% duplicates
- ⏱️ **Save time** — 100x faster than manual cleanup
- 🧘 **Peace of mind** — The satisfaction of a clean drive

## 🔧 Tech Stack

| Component | Technology |
|-----------|-----------|
| Backend | Rust (Stable), Tauri v2 |
| Frontend | Svelte 5 + Vanilla CSS |
| Parallelism | rayon |
| Hashing | xxhash-rust (XXH3_128) |
| File Walking | std::fs no-follow traversal + rayon hashing |
| Safe Delete | trash (Windows Recycle Bin API) |
| Archives | zip (ZIP/JAR/APK content display) |

## 🏗️ Algorithm Details

```
[Filename] → [Preprocessing] → [Tokenization] → [Inverted Index] → [Jaccard Similarity] → [Grouping]
                                                                           ↓
                                                                   [Levenshtein Assist]
                                                                           ↓
                                                                    [XXH3 Hash Verify]
```

**Jaccard Score = |A ∩ B| / |A ∪ B|** (Threshold: 0.8)

---

## Troubleshooting: Per-Tab Similarity Scan Result View

The confirmed Phase 3A roadmap defines the fix for a structural issue where the similarity scan view can remain bound to global state instead of the active MDI tab. If a scan result is shown in the left or right pane and newly created tabs appear in the tab field but do not visibly switch the content, the root cause is that global scan state such as `scanSide` and `scanPath` intercepts `ScanView` rendering regardless of the selected tab.

The resolution standard is to store `ScanSessionState` inside each tab's `leftScan` and `rightScan`, and to filter every progress, result, and cancellation event by `scanId`, `tabId`, and `side`. Completion must be verified with the sequence “Tab A result remains visible → create/select Tab B → Tab B shows an independent file pane → scan/cancel Tab B → Tab A result remains intact.”


# 日本語

## 💡 なぜ MDI Cleaner なのか？

長年蓄積されたファイル — ダウンロードフォルダ、バックアップドライブ、NAS。似た名前のファイルが数万件積み重なっていますが、どれがオリジナルでどれがコピーなのか判別できません。

従来の重複排除ツールは**完全に同一のファイル（ハッシュ一致）**しか検出しません。しかし、実際にディスクを浪費しているのは**「ほぼ同じ」ファイル**です。

**MDI Cleaner** はファイル名の**意味的な類似度**を分析し、これらのファイルを自動的にグループ化します。

## ✨ 主な機能

### 🧠 知的類似度分析
- **Jaccard 類似度アルゴリズム** — ファイル名をトークン化し意味単位で比較
- **転置インデックス最適化** — 共通トークンを持つファイルのみ比較し O(n²) を回避
- **レーベンシュタイン補助検証** — タイプミスやスペースの違いまで検出
- **XXH3 全内容ハッシュ** — ファイル全体をストリーミングし、完全一致を確認

### ⚡ 極限のパフォーマンス
- **Rayon 並列処理** — 全 CPU コアを活用したマルチスレッドスキャン
- **仮想スクロール** — 10万件以上でも60fpsのスムーズなリストレンダリング
- **O(1) インデックス検索** — Map ベースのファイル検索で大規模データに即応
- **グループマップキャッシュ** — 重複計算を排除

### 🎯 スマート自動選択
- 内容ハッシュと現在のファイル ID が一致する**検証済み完全一致グループ**だけで最新ファイル 1 つを自動保存
- 類似度だけのグループは自動削除候補にせず、手動確認が必要
- **回復可能容量**をリアルタイム表示

### 🛡️ 安全な削除
- Windows ごみ箱への削除 — 間違えても復元可能
- アプリ内 Undo は提供せず、Windows ごみ箱から手動で復元

### 🖥️ プレミアム UI/UX
- **ダークテーマ**グラスモーフィズムデザイン
- **5ヶ国語**対応（韓/英/日/中繁/中簡）
- **ファイルプレビュー**パネル — 画像を即座に表示
- **複数のソート**オプション（類似度/節約量/ファイル数/名前）
- **複数のフィルター**（ファイルタイプ + サイズ範囲）
- **Windows エクスプローラー風**選択（Click, Ctrl+Click, Shift+Click, Checkbox）
- 右クリック**コンテキストメニュー**

## 🚀 インストールと使用法

### 方法 1: ポータブル（インストール不要）
1. [Releases](../../releases) から `MDI_Cleaner_Portable.exe` をダウンロード
2. ダブルクリックですぐ実行
3. ポータブル版はインストーラーを使わない raw 実行ファイルで、Microsoft Edge WebView2 Runtime が必要です。

### 方法 2: インストーラー
1. [Releases](../../releases) から `MDI_Cleaner_x64-setup.exe` をダウンロード
2. インストールウィザードに従う

### 方法 3: ソースからビルド
```bash
# 前提条件: Rust, Node.js, npm
git clone https://github.com/Yupkidangju/MDI_Cleaner.git
cd mdi-cleaner
npm install
powershell -File build.ps1 -Type portable
```

## 🤝 期待される効果

- 💾 **ディスク容量の回復** — 通常 20〜60% の重複を発見
- ⏱️ **時間の節約** — 手動整理の 100 倍以上高速
- 🧘 **心の平安** — きれいに整理されたドライブの爽快感

---

## トラブルシューティング: タブ別類似度分析結果画面

確定済みの Phase 3A ロードマップは、類似度分析画面がアクティブな MDI タブではなくグローバル状態に固定される構造的な問題を解決するための基準である。左または右ペインに分析結果が表示された後、新しいタブがタブ領域には表示されるのに内容が切り替わらないように見える場合、原因は `scanSide` や `scanPath` のようなルートグローバル状態が、選択中のタブとは無関係に `ScanView` のレンダリングを奪うことにある。

解決基準は、各タブの `leftScan` と `rightScan` に `ScanSessionState` を保持し、すべての進捗・結果・キャンセルイベントを `scanId`、`tabId`、`side` でフィルタリングすることである。完了検証は「Tab A の結果を維持 → Tab B を作成・選択 → Tab B が独立したファイルペインを表示 → Tab B をスキャン・キャンセル → Tab A の結果が維持される」の順序で行う。


# 繁體中文

## 💡 為什麼選擇 MDI Cleaner？

多年累積的檔案 — 下載資料夾、備份硬碟、NAS。數萬個類似名稱的檔案堆積如山，但你無法分辨哪個是原檔、哪個是副本。

傳統的重複刪除工具只能找到**完全相同的檔案（雜湊匹配）**。但真正浪費磁碟空間的是那些**「幾乎相同」的檔案**。

**MDI Cleaner** 分析檔案名稱的**語義相似度**，自動將這些檔案分組。

## ✨ 核心功能

### 🧠 智慧型相似度分析
- **Jaccard 相似度演算法** — 將檔名斷詞後進行語義比較
- **倒排索引最佳化** — 僅比較共享共同標記的檔案，避免 O(n²)
- **Levenshtein 輔助驗證** — 捕捉錯字和空格差異
- **XXH3 全內容雜湊** — 串流雜湊完整檔案後，才確認為完全相同

### ⚡ 極致效能
- **Rayon 平行處理** — 利用所有 CPU 核心的多執行緒掃描
- **虛擬捲動** — 10 萬+ 檔案也能 60fps 流暢渲染
- **O(1) 索引查詢** — Map 為基礎的檔案查詢，大規模資料即時回應

### 🎯 智慧自動選取
- 只在內容雜湊與目前檔案識別均一致的**已驗證完全相同群組**中保留最新檔案
- 僅相似的群組必須人工確認，不會自動選為刪除目標
- **可回收空間**即時顯示

### 🛡️ 安全刪除
- 刪除至 Windows 資源回收筒 — 誤刪可復原
- 不提供應用程式內 Undo；請從 Windows 資源回收筒手動還原

### 🖥️ 精品 UI/UX
- **深色主題**玻璃擬態設計
- **5 種語言**支援
- **檔案預覽**面板 — 圖片即時顯示
- **多重排序 / 篩選**功能
- **Windows 檔案總管風格**選取
- 右鍵**快捷選單**

## 🚀 安裝與使用

### 方式 1：免安裝版
1. 從 [Releases](../../releases) 下載 `MDI_Cleaner_Portable.exe`
2. 雙擊直接執行
3. 免安裝版是未封裝安裝程式的 raw 執行檔，需要 Microsoft Edge WebView2 Runtime。

### 方式 2：安裝版
1. 從 [Releases](../../releases) 下載 `MDI_Cleaner_x64-setup.exe`
2. 按照安裝精靈操作

### 方式 3：從原始碼建置
```bash
git clone https://github.com/Yupkidangju/MDI_Cleaner.git
cd mdi-cleaner
npm install
powershell -File build.ps1 -Type portable
```

## 🤝 預期效果

- 💾 **回收磁碟空間** — 通常發現 20～60% 重複
- ⏱️ **節省時間** — 比手動整理快 100 倍以上
- 🧘 **身心愉悅** — 整潔硬碟帶來的舒暢感

---

## 疑難排解：分頁式相似度分析結果畫面

已確認的 Phase 3A 路線圖用於修正相似度分析畫面被全域狀態固定，而不是跟隨目前 MDI 分頁的結構性問題。若左側或右側窗格顯示分析結果後，新分頁雖然出現在分頁列中，但點選後內容看似沒有切換，根本原因是 `scanSide`、`scanPath` 等根層級全域掃描狀態不依目前分頁而攔截 `ScanView` 的渲染。

解決基準是在每個分頁的 `leftScan` 與 `rightScan` 中保存 `ScanSessionState`，並以 `scanId`、`tabId`、`side` 過濾所有進度、結果與取消事件。完成驗證應依序執行「Tab A 保持結果 → 建立並選取 Tab B → Tab B 顯示獨立檔案窗格 → 對 Tab B 掃描或取消 → Tab A 結果仍保持」。


# 简体中文

## 💡 为什么选择 MDI Cleaner？

多年积累的文件 — 下载文件夹、备份硬盘、NAS。成千上万个名称相似的文件堆积如山，但你分不清哪个是原件、哪个是副本。

传统的去重工具只能找到**完全相同的文件（哈希匹配）**。但真正浪费磁盘空间的是那些**"几乎相同"的文件**。

**MDI Cleaner** 分析文件名的**语义相似度**，自动将这些文件分组。

## ✨ 核心功能

### 🧠 智能相似度分析
- **Jaccard 相似度算法** — 对文件名进行分词后语义比较
- **倒排索引优化** — 仅比较共享相同词元的文件，避免 O(n²)
- **Levenshtein 辅助验证** — 捕捉拼写错误和空格差异
- **XXH3 全内容哈希** — 对完整文件进行流式哈希后，才确认完全相同

### ⚡ 极致性能
- **Rayon 并行处理** — 利用所有 CPU 核心的多线程扫描
- **虚拟滚动** — 10万+ 文件也能 60fps 流畅渲染
- **O(1) 索引查询** — 基于 Map 的文件查询，大规模数据即时响应

### 🎯 智能自动选择
- 仅在内容哈希和当前文件标识均一致的**已验证完全相同组**中保留最新文件
- 仅相似的组必须人工确认，不会自动选为删除目标
- **可回收空间**实时显示

### 🛡️ 安全删除
- 删除至 Windows 回收站 — 误删可恢复
- 不提供应用内 Undo；请从 Windows 回收站手动恢复

### 🖥️ 精品 UI/UX
- **深色主题**玻璃拟态设计
- **5 种语言**支持
- **文件预览**面板 — 图片即时显示
- **多重排序 / 筛选**功能
- **Windows 资源管理器风格**选择
- 右键**快捷菜单**

## 🚀 安装与使用

### 方式 1：免安装版
1. 从 [Releases](../../releases) 下载 `MDI_Cleaner_Portable.exe`
2. 双击直接运行
3. 免安装版是未封装安装程序的 raw 可执行文件，需要 Microsoft Edge WebView2 Runtime。

### 方式 2：安装版
1. 从 [Releases](../../releases) 下载 `MDI_Cleaner_x64-setup.exe`
2. 按照安装向导操作

### 方式 3：从源码构建
```bash
git clone https://github.com/Yupkidangju/MDI_Cleaner.git
cd mdi-cleaner
npm install
powershell -File build.ps1 -Type portable
```

## 🤝 预期效果

- 💾 **回收磁盘空间** — 通常发现 20～60% 重复
- ⏱️ **节省时间** — 比手动整理快 100 倍以上
- 🧘 **身心愉悦** — 整洁硬盘带来的舒畅感

---

## 故障排查：按标签页隔离的相似度分析结果画面

已确认的 Phase 3A 路线图用于修复相似度分析画面被全局状态固定，而不是跟随当前 MDI 标签页的结构性问题。如果左侧或右侧面板显示分析结果后，新标签页虽然出现在标签栏中，但点击后内容看起来没有切换，根本原因是 `scanSide`、`scanPath` 等根级全局扫描状态不依赖当前标签页而拦截 `ScanView` 渲染。

解决基准是在每个标签页的 `leftScan` 与 `rightScan` 中保存 `ScanSessionState`，并用 `scanId`、`tabId`、`side` 过滤所有进度、结果和取消事件。完成验证应按“Tab A 保持结果 → 创建并选择 Tab B → Tab B 显示独立文件面板 → 对 Tab B 扫描或取消 → Tab A 结果仍保持”的顺序执行。

## 📜 License

This project is licensed under the **Apache License 2.0** — see the [LICENSE](LICENSE) file for details.

```
Copyright 2025 MDI Cleaner Contributors

Licensed under the Apache License, Version 2.0 (the "License");
you may not use this file except in compliance with the License.
You may obtain a copy of the License at

    http://www.apache.org/licenses/LICENSE-2.0
```

## 🤗 Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

1. Fork the project
2. Create your feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'feat: add amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

## ⭐ Star History

If this project helped you reclaim your disk space and sanity, please give it a ⭐!

---

<p align="center">
  Made with 🧹 and ❤️ by the MDI Cleaner team
</p>

---

## Phase 4 Roadmap — Windows Explorer UX Adaptation / Windows 탐색기 UX 선별 이식

### 한국어

Phase 4에서는 Windows 11 파일 탐색기의 사용자 경험 중 `MDI_Cleaner`의 이중 패널, MDI 탭, 유사도 분석 기반 파일 정리 목적과 직접 연결되는 기능만 선별해 이식할 예정이다. Microsoft는 파일 탐색기를 파일과 폴더를 찾고, 열고, 정리하고, 관리하는 기본 도구로 설명하며, Windows 11 업데이트에서는 Gallery, Details pane, 탭 복원, 공유 및 압축 관련 개선도 언급된다.[^phase4-readme-1] [^phase4-readme-2]

| 단계 | 예정 기능 | 목적 |
|---|---|---|
| Phase 4A | 보기 모드, 숨김 항목 표시, 확장자 표시, 항목 체크박스 | Explorer에 익숙한 표시·선택 경험 제공 |
| Phase 4B | Breadcrumb 주소바, Quick access/즐겨찾기, 탭 세션 복원 | 자주 쓰는 경로와 작업 맥락 복원 |
| Phase 4C | 고급 검색, 필터, 결과 탭 | 대량 파일 조건 검색과 정리 효율 강화 |
| Phase 4D | Details pane, Preview pane | 삭제·이동 전 빠른 판단 지원 |
| Phase 4E | 가상 이미지 갤러리, 파일 버전 썸네일 캐시 | 대량 이미지 폴더의 가시 영역 중심 정리 |
| Phase 4F | ZIP 압축/해제, 탐색기에서 보기 | 정리 후 보관 및 OS 기본 앱 연동 |

OneDrive, Microsoft 365, Entra ID, Android 공유, Windows Shell 컨텍스트 메뉴 완전 호환은 직접 구현 대상에서 제외한다. 해당 기능들은 계정, 권한, Shell 확장, 외부 디바이스 의존성이 크기 때문에 로컬 파일 정리 도구의 안정성을 우선한다.

100k 실제 scan, Icons DnD, job remount, NSIS 설치·기동·제거 gate는 통과했다. 다만 verified-delete path rebinding 위험이 인간 보안 책임자에 의해 승인되지 않았고 실제 외장 드라이브 identity race와 물리 cross-volume 실패 주입이 남아 있어 HOLD를 유지한다. Windows 11 동등성은 주장하지 않는다.

5·6차 감사 보정으로 copy/move는 모든 진입점에서 작업 ID별 진행·취소를 제공하고 가상 목록은 화면 밖 키보드 이동을 지원한다. release WebView는 Desktop/Documents/Downloads와 사용자가 OS 폴더 선택창에서 고른 session root만 접근하며, grant는 앱 종료 시 폐기된다.

### English

Phase 4 will selectively adapt Windows 11 File Explorer experiences that directly improve `MDI_Cleaner`'s dual-pane, MDI-tab, and similarity-driven cleanup workflow. The priority is not to clone Explorer, but to add practical local-file navigation, display, search, preview, and cleanup-assistance features.

| Phase | Planned Features | Goal |
|---|---|---|
| Phase 4A | View modes, hidden items, file extensions, item checkboxes | Familiar display and selection controls |
| Phase 4B | Breadcrumb address bar, Quick access/favorites, tab session restore | Faster navigation and workspace recovery |
| Phase 4C | Advanced search, filters, result tabs | Large-folder cleanup by conditions |
| Phase 4D | Details pane, Preview pane | Faster keep/delete/move decisions |
| Phase 4E | Virtual image gallery, versioned thumbnail cache | Viewport-bounded cleanup for large image folders |
| Phase 4F | ZIP archive/extract, Show in Explorer | Post-cleanup archiving and OS integration |

OneDrive, Microsoft 365, Entra ID, Android sharing, and full Windows Shell context-menu compatibility are out of scope for direct implementation.

Actual 100k scanning, Icons DnD, job remount, and NSIS install/start/uninstall gates now pass. HOLD remains because verified-delete path rebinding is not approved by the human security owner and external-drive identity-race and physical cross-volume failure-injection evidence remain. Windows 11 parity is not claimed.

The fifth/sixth-audit remediation gives every copy/move entry point job-scoped progress and cancellation, and virtual lists support offscreen keyboard navigation. The release WebView can access Desktop, Documents, Downloads, and only session roots selected through the OS folder picker; grants are cleared when the app exits.

### 日本語

Phase 4 では、Windows 11 のファイル エクスプローラー体験のうち、`MDI_Cleaner` の二画面パネル、MDI タブ、類似度分析によるファイル整理に直接役立つ機能だけを選別して導入する予定である。Explorer の完全な複製ではなく、ローカルファイルの表示、移動、検索、プレビュー、整理判断を強化することを目的とする。

| フェーズ | 予定機能 | 目的 |
|---|---|---|
| Phase 4A | 表示モード、隠し項目、拡張子表示、項目チェックボックス | 慣れた表示・選択操作を提供 |
| Phase 4B | Breadcrumb アドレスバー、Quick access、お気に入り、タブ復元 | ナビゲーションと作業状態復元を強化 |
| Phase 4C | 高度な検索、フィルター、検索結果タブ | 大量ファイルの条件整理を支援 |
| Phase 4D | Details pane、Preview pane | 削除・移動前の判断を高速化 |
| Phase 4E | 仮想画像ギャラリー、バージョン付きサムネイルキャッシュ | 大量画像フォルダーを表示範囲中心に整理 |
| Phase 4F | ZIP 圧縮・展開、エクスプローラーで表示 | 整理後の保管と OS 連携 |

OneDrive、Microsoft 365、Entra ID、Android 共有、Windows Shell コンテキストメニュー完全互換は直接実装の対象外とする。

実際の10万件スキャン、Icons DnD、job remount、NSISインストール・起動・削除gateは通過しました。verified-deleteのpath rebindingが人間のセキュリティ責任者に未承認で、外付けドライブidentity raceと物理cross-volume失敗注入が残るためHOLDを維持します。Windows 11同等性は主張しません。

第5・6次監査対応では、すべてのcopy/move入口にジョブ単位の進捗とキャンセルを追加し、仮想リストは画面外へのキーボード移動に対応しました。release WebViewがアクセスできるのはDesktop、Documents、DownloadsとOSフォルダーピッカーで選択したセッションルートのみで、grantはアプリ終了時に破棄されます。

### 繁體中文

Phase 4 將選擇性移植 Windows 11 檔案總管中，能直接強化 `MDI_Cleaner` 雙窗格、MDI 分頁與相似度分析整理流程的功能。目標不是完整複製 Explorer，而是提升本機檔案的瀏覽、顯示、搜尋、預覽與整理判斷效率。

| 階段 | 規劃功能 | 目的 |
|---|---|---|
| Phase 4A | 檢視模式、隱藏項目、副檔名顯示、項目核取方塊 | 提供熟悉的顯示與選取體驗 |
| Phase 4B | Breadcrumb 位址列、Quick access/我的最愛、分頁工作階段復原 | 加速導覽並恢復工作脈絡 |
| Phase 4C | 進階搜尋、篩選、結果分頁 | 強化大量檔案條件整理 |
| Phase 4D | Details pane、Preview pane | 加快刪除、移動與保留判斷 |
| Phase 4E | 虛擬圖片藝廊、版本化縮圖快取 | 以可見範圍整理大量圖片資料夾 |
| Phase 4F | ZIP 壓縮/解壓縮、在檔案總管中顯示 | 整理後封存與 OS 整合 |

OneDrive、Microsoft 365、Entra ID、Android 分享與 Windows Shell 右鍵選單完整相容不屬於直接實作範圍。

實際10萬項掃描、Icons DnD、job remount與NSIS安裝／啟動／移除gate已通過。verified-delete path rebinding尚未獲人類安全負責人批准，且外接磁碟identity race與實體cross-volume失敗注入仍待驗證，因此維持HOLD。不宣稱達到Windows 11同等性。

第五、六次稽核修正為所有copy/move入口提供工作ID範圍的進度與取消，虛擬清單也支援移動至畫面外項目。release WebView只能存取Desktop、Documents、Downloads及使用者透過OS資料夾選擇器選取的工作階段根目錄；grant會在應用程式結束時清除。

### 简体中文

Phase 4 将选择性移植 Windows 11 文件资源管理器中，能够直接增强 `MDI_Cleaner` 双面板、MDI 标签页和相似度分析整理流程的功能。目标不是完整复制 Explorer，而是提升本地文件浏览、显示、搜索、预览和整理判断效率。

| 阶段 | 规划功能 | 目的 |
|---|---|---|
| Phase 4A | 视图模式、隐藏项目、扩展名显示、项目复选框 | 提供熟悉的显示与选择体验 |
| Phase 4B | Breadcrumb 地址栏、Quick access/收藏夹、标签会话恢复 | 加速导航并恢复工作上下文 |
| Phase 4C | 高级搜索、筛选、结果标签页 | 强化大量文件条件整理 |
| Phase 4D | Details pane、Preview pane | 加快删除、移动和保留判断 |
| Phase 4E | 虚拟图片图库、版本化缩略图缓存 | 按可见范围整理大型图片文件夹 |
| Phase 4F | ZIP 压缩/解压、在资源管理器中显示 | 整理后归档与 OS 集成 |

OneDrive、Microsoft 365、Entra ID、Android 分享以及 Windows Shell 右键菜单完全兼容不属于直接实现范围。

真实10万项扫描、Icons DnD、job remount以及NSIS安装／启动／卸载gate已通过。verified-delete path rebinding尚未获人类安全负责人批准，且外置磁盘identity race与物理cross-volume失败注入仍待验证，因此维持HOLD。不宣称达到Windows 11同等性。

第五、六次审计修复为所有copy/move入口提供作业ID范围的进度和取消，虚拟列表也支持移动到屏幕外项目。release WebView只能访问Desktop、Documents、Downloads以及用户通过OS文件夹选择器选取的会话根目录；grant会在应用退出时清除。

[^phase4-readme-1]: Microsoft Support, “File Explorer in Windows”, https://support.microsoft.com/en-us/windows/file-explorer-in-windows-ef370130-1cca-9dc5-e0df-2f7416fe1cb1
[^phase4-readme-2]: Microsoft Support, “Inside this update”, https://support.microsoft.com/en-us/windows/inside-this-update-93c5c27c-f96e-43c2-a08e-5812d92f220d


## Phase 4A View Options

Phase 4A introduces panel-scoped view options inspired by Windows File Explorer while preserving the dual-pane and multi-tab architecture of MDI Cleaner. Each tab keeps independent left and right pane settings, so changing the active pane does not affect other panes or tabs.

| Option | Description |
|---|---|
| Details/List/Icons | Switches the active pane presentation mode. |
| Hidden | Reloads the current directory with hidden items included or excluded. |
| Extensions | Shows or hides filename extensions without changing actual file paths. |
| Checkboxes | Displays item checkboxes synchronized with the existing selection model. |

### Phase 4A 보기 옵션

Phase 4A에서는 Windows 파일 탐색기형 보기 옵션을 선별 이식하되, MDI Cleaner의 듀얼 패널·다중 탭 구조를 유지한다. 각 탭은 좌/우 패널별 보기 설정을 독립적으로 보존하므로, 활성 패널의 변경이 다른 패널이나 다른 탭을 오염시키지 않는다.

<!-- PHASE4B_IMPLEMENTATION_START -->

## Phase 4B Feature Update / 기능 업데이트

### 한국어

`2.1.0-alpha.5`에서는 Breadcrumb 주소바, 빠른 실행, 패널별 뒤로/앞으로 탐색 히스토리, 앱 세션 복원이 추가되었다. 좌우 패널과 탭의 탐색 기록은 서로 분리되며, 빠른 실행 또는 주소 입력으로 이동할 때는 백엔드 경로 검증을 먼저 수행한다.

### English

Version `2.1.0-alpha.5` adds breadcrumb navigation, Quick access, per-pane back/forward history, and session restoration. Navigation history is isolated by tab and pane, and typed or pinned paths are validated before navigation is committed.

### 日本語

`2.1.0-alpha.5` では、パンくずリスト、クイックアクセス、ペイン別の戻る/進む履歴、セッション復元を追加した。履歴はタブとペイン単位で分離され、入力または固定されたパスは移動前に検証される。

### 繁體中文

`2.1.0-alpha.5` 新增 Breadcrumb 位址列、快速存取、分窗格返回/前進歷史與工作階段還原。導覽歷史依分頁與窗格隔離，輸入或釘選路徑會先驗證後再切換。

### 简体中文

`2.1.0-alpha.5` 新增 Breadcrumb 地址栏、快速访问、按窗格隔离的后退/前进历史以及会话恢复。导航历史按标签页与窗格隔离，输入或固定路径会先验证再跳转。

<!-- PHASE4B_IMPLEMENTATION_END -->


<!-- PHASE4C_IMPLEMENTED_V2_1_0_ALPHA_6 -->

### Phase 4C Advanced Search / 고급 검색 (2.1.0-alpha.6)

Phase 4C adds an isolated advanced search flow for each tab and pane. Users can search from the current pane path, include subfolders, toggle case sensitivity, filter files or folders, limit result count, cancel the active search, and review matches in a dedicated result tab without destroying the current folder view. The frontend calls the Rust IPC commands `search_files` and `cancel_search`, while progress is isolated by `tabId + side + searchId`.

| Language | Summary |
|---|---|
| 한국어 | 현재 패널 경로 기준 고급 검색, 검색 취소, 진행률, 결과 탭을 추가했습니다. |
| English | Added pane-scoped advanced search, cancellation, progress, and a dedicated result tab. |
| 日本語 | パネル単位の高度検索、キャンセル、進捗表示、検索結果タブを追加しました。 |
| 繁體中文 | 新增面板範圍的進階搜尋、取消、進度與搜尋結果分頁。 |
| 简体中文 | 新增面板范围的高级搜索、取消、进度与搜索结果标签页。 |

## 동시 탭 닫기 안정성 / Concurrent Tab Close Safety

### 한국어

파일 작업 취소를 기다리는 동안 여러 탭을 동시에 닫아도 앱은 close transaction을 순서대로 처리하고 최소 한 탭을 유지합니다. 닫기 예약 중이거나 마지막 탭을 제거할 수 있는 닫기 버튼은 일시적으로 비활성화됩니다.
탭을 닫은 뒤에는 남은 활성 탭으로 키보드 focus와 접근성 selection이 복원됩니다.

### English

When multiple tabs are closed while file-operation cancellation is pending, the app serializes close transactions and always keeps at least one tab. Close controls are temporarily disabled for reserved tabs and when another close would remove the final tab.
After a tab closes, keyboard focus and accessibility selection move to the remaining active tab.

### 日本語

ファイル操作のキャンセル待機中に複数のタブを同時に閉じても、終了処理は順番に実行され、少なくとも1つのタブが残ります。予約済みのタブや最後のタブを削除する可能性がある閉じるボタンは一時的に無効になります。
タブを閉じた後、キーボードフォーカスとアクセシビリティ選択は残っているアクティブタブへ移動します。

### 繁體中文

檔案作業等待取消時，即使同時關閉多個分頁，應用程式也會依序執行關閉交易並至少保留一個分頁。已預約關閉或可能移除最後分頁的關閉按鈕會暫時停用。
關閉分頁後，鍵盤焦點與無障礙選取會移至剩餘的作用中分頁。

### 简体中文

文件操作等待取消时，即使同时关闭多个标签页，应用也会按顺序执行关闭事务并至少保留一个标签页。已预约关闭或可能移除最后标签页的关闭按钮会暂时禁用。
关闭标签页后，键盘焦点和无障碍选择会移动到剩余的活动标签页。
