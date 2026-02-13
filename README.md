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
- **XXH3 부분 해시** — 파일 Head/Tail 4KB만 해싱하여 초고속 중복 확인

### ⚡ 극한의 성능
- **Rayon 병렬 처리** — 모든 CPU 코어를 활용한 멀티스레드 스캔
- **가상 스크롤** — 10만+ 파일도 60fps로 부드러운 리스트 렌더링
- **O(1) 인덱스 조회** — Map 기반 파일 조회로 대규모 데이터 즉응
- **그룹맵 캐시** — 반복 연산 제거

### 🎯 스마트 자동 선택
- 각 그룹에서 **최신 날짜 + 최대 크기** 파일 1개를 자동 보존
- 나머지를 한 번의 클릭으로 일괄 선택
- **절약 가능 용량** 실시간 표시

### 🛡️ 안전 삭제
- Windows 휴지통으로 삭제 — 실수해도 복구 가능
- Undo 스택으로 즉시 되돌리기

### 🖥️ 프리미엄 UI/UX
- **다크 테마** 글래스모피즘 디자인
- **5개 국어** 지원 (한/영/일/중번/중간)
- **파일 미리보기** 패널 — 이미지 즉시 표시
- **다중 정렬** (유사도/절약량/파일수/이름)
- **다중 필터** (파일 유형 + 크기 범위)
- **Windows 탐색기 스타일** 선택 (Click, Ctrl+Click, Shift+Click, Checkbox)
- 우클릭 **컨텍스트 메뉴**

## 📊 성능 벤치마크

| 파일 수 | 스캔 시간 | 그룹화 시간 | 자동선택 |
|---------|----------|------------|---------|
| 1,000 | ~1초 | ~0.5초 | 즉시 |
| 10,000 | ~3초 | ~2초 | 즉시 |
| 100,000 | ~15초 | ~8초 | ~50ms |

> 테스트 환경: Ryzen 7 5800X / NVMe SSD / Windows 11

## 🚀 설치 및 사용법

### 방법 1: 포터블 (설치 불필요)
1. [Releases](../../releases) 페이지에서 `MDI_Cleaner_Portable.exe` 다운로드
2. 더블클릭으로 바로 실행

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
4. **자동 선택** — `자동 선택` 버튼으로 오래된/작은 파일 일괄 선택
5. **수동 조정** — 체크박스로 개별 파일 선택/해제 (스크롤해도 유지!)
6. **안전 삭제** — `삭제` 버튼 → 확인 → 휴지통으로 이동
7. **되돌리기** — 실수했다면 `Undo` 버튼으로 복원

## 🤝 예상 효과

- 💾 **디스크 공간 회복** — 일반적으로 20~60% 중복 발견
- ⏱️ **시간 절약** — 수동 정리 대비 100배 이상 빠름
- 🧘 **정신 건강** — 깔끔하게 정리된 드라이브의 쾌감

## 🔧 기술 스택

| 구성요소 | 기술 |
|---------|------|
| 백엔드 | Rust (Stable), Tauri v2 |
| 프론트엔드 | Vanilla JS + CSS (프레임워크 없음) |
| 병렬 처리 | rayon |
| 해싱 | xxhash-rust (XXH3_128) |
| 파일 탐색 | jwalk (병렬 디렉토리 워킹) |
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
- **XXH3 Partial Hash** — Hashes only file Head/Tail 4KB for ultra-fast duplicate confirmation

### ⚡ Extreme Performance
- **Rayon Parallel Processing** — Multi-threaded scanning utilizing all CPU cores
- **Virtual Scrolling** — Smooth 60fps list rendering even with 100K+ files
- **O(1) Index Lookup** — Map-based file lookup for instant response on massive datasets
- **Group Map Cache** — Eliminates redundant computation

### 🎯 Smart Auto-Selection
- Automatically preserves **1 file per group** (newest date + largest size)
- Select all duplicates with a single click
- **Recoverable space** displayed in real-time

### 🛡️ Safe Deletion
- Deletes to Windows Recycle Bin — recoverable if you make a mistake
- Instant undo with undo stack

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
4. **Auto-select** — Click `Auto Select` to batch-select older/smaller duplicates
5. **Fine-tune** — Toggle individual files via checkbox (persists through scrolling!)
6. **Safe delete** — Click `Delete` → Confirm → Moved to Recycle Bin
7. **Undo** — Made a mistake? Click `Undo` to restore

## 🤝 Expected Benefits

- 💾 **Recover disk space** — Typically finds 20~60% duplicates
- ⏱️ **Save time** — 100x faster than manual cleanup
- 🧘 **Peace of mind** — The satisfaction of a clean drive

## 🔧 Tech Stack

| Component | Technology |
|-----------|-----------|
| Backend | Rust (Stable), Tauri v2 |
| Frontend | Vanilla JS + CSS (zero frameworks) |
| Parallelism | rayon |
| Hashing | xxhash-rust (XXH3_128) |
| File Walking | jwalk (parallel directory walking) |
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
- **XXH3 部分ハッシュ** — ファイルのHead/Tail 4KBのみハッシュし超高速重複確認

### ⚡ 極限のパフォーマンス
- **Rayon 並列処理** — 全 CPU コアを活用したマルチスレッドスキャン
- **仮想スクロール** — 10万件以上でも60fpsのスムーズなリストレンダリング
- **O(1) インデックス検索** — Map ベースのファイル検索で大規模データに即応
- **グループマップキャッシュ** — 重複計算を排除

### 🎯 スマート自動選択
- 各グループで**最新日付 + 最大サイズ**のファイル 1 つを自動保存
- ワンクリックで重複ファイルを一括選択
- **回復可能容量**をリアルタイム表示

### 🛡️ 安全な削除
- Windows ごみ箱への削除 — 間違えても復元可能
- Undo スタックで即座に元に戻す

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
- **XXH3 部分雜湊** — 僅雜湊檔案 Head/Tail 4KB，實現超高速重複確認

### ⚡ 極致效能
- **Rayon 平行處理** — 利用所有 CPU 核心的多執行緒掃描
- **虛擬捲動** — 10 萬+ 檔案也能 60fps 流暢渲染
- **O(1) 索引查詢** — Map 為基礎的檔案查詢，大規模資料即時回應

### 🎯 智慧自動選取
- 每個群組自動保留**最新日期 + 最大容量**的 1 個檔案
- 一鍵批次選取所有重複檔案
- **可回收空間**即時顯示

### 🛡️ 安全刪除
- 刪除至 Windows 資源回收筒 — 誤刪可復原
- 透過 Undo 堆疊即時還原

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
- **XXH3 局部哈希** — 仅哈希文件 Head/Tail 4KB，实现超高速重复确认

### ⚡ 极致性能
- **Rayon 并行处理** — 利用所有 CPU 核心的多线程扫描
- **虚拟滚动** — 10万+ 文件也能 60fps 流畅渲染
- **O(1) 索引查询** — 基于 Map 的文件查询，大规模数据即时响应

### 🎯 智能自动选择
- 每组自动保留**最新日期 + 最大体积**的 1 个文件
- 一键批量选择所有重复文件
- **可回收空间**实时显示

### 🛡️ 安全删除
- 删除至 Windows 回收站 — 误删可恢复
- 通过 Undo 栈即时撤销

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
