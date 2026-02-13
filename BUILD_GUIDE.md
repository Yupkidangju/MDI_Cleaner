# 빌드 가이드

## 대상 환경
- Windows x64
- Rust 최신 안정 버전
- Node.js LTS

## 구성 요소
- Rust 백엔드: src-tauri (Tauri v2)
- 프론트엔드: 정적 UI (src/ui)

## 빌드 방법 (PowerShell 스크립트)
프로젝트 루트에 포함된 `build.ps1` 파일을 통해 간편하게 빌드할 수 있습니다.

### 1. 인터랙티브 모드 (권장)
옵션 없이 실행하면 메뉴가 표시됩니다.
```powershell
.\build.ps1
```

### 2. 명령형 모드
특정 빌드 타입을 지정하여 즉시 실행합니다.
```powershell
# 설치형(NSIS)만 빌드
.\build.ps1 -Type install

# 포터블형만 빌드
.\build.ps1 -Type portable

# 모두 빌드
.\build.ps1 -Type all
```

## 빌드 결과물
빌드가 완료되면 프로젝트 루트의 `/output` 폴더에 결과물이 생성됩니다.
- `MDI Cleaner_x64_ko-KR_setup.exe` (설치형)
- `MDI Cleaner_x64.exe` (포터블형)

## 수동 빌드 (개발자용)
1. 의존성 설치: `npm install`
2. Tauri 빌드 실행: `npx tauri build --bundles nsis,portable`
3. 결과물 확인: `src-tauri/target/release/bundle/`

## 유의 사항
- 빌드 스크립트 실행 시 기존에 실행 중인 앱 인스턴스가 있으면 자동으로 종료합니다.
- 데이터베이스는 SQLite 3 WAL 모드를 사용합니다.
- 대규모 스캔 성능을 위해 병렬 처리(rayon)가 적용되어 있습니다.
- 빌드 시 관리자 권한이 필요할 수 있습니다 (Windows SDK 관련).
