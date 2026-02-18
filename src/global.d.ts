/**
 * MDI Cleaner — 전역 Window 확장 타입 선언
 * [v2.0.0-alpha.3] 전역 함수/객체에 대한 TypeScript 인터페이스 정의
 * 이 파일은 런타임에 영향 없이 IDE 린트 에러만 해결합니다.
 */

// 컨텍스트 메뉴 항목 타입 (일반 항목 또는 구분선)
interface MdiCtxMenuItem {
    label?: string;
    icon?: string;
    shortcut?: string;
    action?: () => void;
    separator?: boolean;
}

// 클립보드 상태 타입
interface MdiClipboardState {
    mode: "copy" | "cut" | "";
    paths: string[];
}

// 파일 작업 인터페이스
interface MdiFileOps {
    copy: () => void;
    cut: () => void;
    paste: () => void;
    delete: () => void;
    rename: () => void;
    newFolder: () => void;
    selectAll: () => void;
    refresh: () => void;
    properties: () => void;
    getClipboard?: () => MdiClipboardState;
    [key: string]: any;
}

declare global {
    interface Window {
        /** 토스트 알림 표시 */
        __mdi_toast?: (message: string, type: string, duration?: number) => void;

        /** 컨텍스트 메뉴 표시 */
        __mdi_ctxmenu?: (e: MouseEvent, items: MdiCtxMenuItem[]) => void;

        /** 클립보드 상태 관리 */
        __mdi_clipboard?: MdiClipboardState;

        /** 파일 작업 인터페이스 (리본 메뉴에서 호출) */
        __mdi_fileOps?: MdiFileOps;

        /** 유사도 스캔 시작 */
        __mdi_startScan?: (targetPath?: string, targetSide?: string) => void;

        /** 드래그 중인 파일 데이터 (JSON 문자열) */
        __mdi_dragData?: string | null;

        /** 커스텀 드래그 상태 (마우스 기반 DnD) */
        __mdi_dragging?: {
            sourcePaths: string[];
            sourceDir: string;
            sourceSide: string;
        } | null;
    }
}

export { };
