# 빌드 가이드

## 대상 환경
- Windows x64
- Rust 최신 안정 버전
- Node.js LTS (v18+)

## 구성 요소
- Rust 백엔드: src-tauri (Tauri v2)
- 프론트엔드: Vite + Svelte 5 (src/)
- 빌드 출력: dist/ (Vite 번들) → src-tauri에서 참조

## 개발 모드

### Vite 단독 (프론트엔드만 확인)
```powershell
npm run dev
# http://localhost:1420/ 에서 확인 (Tauri 백엔드 없이)
```

### Tauri 통합 (권장)
```powershell
npx tauri dev
# Vite dev 서버 + Rust 백엔드 동시 기동
# 파일 트리, 파일 목록 등 실제 디스크 연동 가능
```

## 프로덕션 빌드

### 1. PowerShell 스크립트 (권장)
```powershell
.\build.ps1
```
옵션: `-Type install` (NSIS), `-Type portable`, `-Type all`

### 2. 수동 빌드
```powershell
# 의존성 설치
npm install

# Tauri 빌드
npx tauri build --bundles nsis,portable
```

## 빌드 결과물
빌드 완료 시 `/output` 폴더에 결과물 생성:
- `MDI Cleaner_x64_ko-KR_setup.exe` (설치형)
- `MDI Cleaner_x64.exe` (포터블형)

## 유의 사항
- Node.js 의존성: `npm install`로 Vite, Svelte 등 설치 필요
- Rust 의존성: `cargo build`가 자동으로 크레이트 다운로드/컴파일
- Tauri v2 ACL: 새 백엔드 커맨드 추가 시 `src-tauri/permissions/allow-custom-commands.json`에 등록 필수
- 빌드 스크립트 실행 시 기존 앱 인스턴스 자동 종료
- 대규모 스캔 성능을 위해 병렬 처리(rayon) 적용
- 빌드 시 관리자 권한이 필요할 수 있음 (Windows SDK 관련)
