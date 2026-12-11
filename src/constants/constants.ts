import { Game } from "@/types/types";
import { InjectionKey } from "vue";

export const EXECUTABLE_OS = {
    WINDOWS: 'win32',
    DARWIN: 'darwin',
    LINUX: 'linux',
    ANDROID: 'android',
    IOS: 'ios',
} as const;

export const GameActionsKey = Symbol() as InjectionKey<string>;

// Helper to get current OS
export function getCurrentOS(): string {
    // Detect OS from Tauri internals, navigator.platform, or userAgent
    const rawPlatform =
        (window as any).__TAURI_INTERNALS__?.platform ||
        navigator.platform ||
        navigator.userAgent ||
        '';
    const platform = String(rawPlatform).toLowerCase();

    if (platform.includes('win')) return EXECUTABLE_OS.WINDOWS;
    if (platform.includes('mac') || platform.includes('darwin')) return EXECUTABLE_OS.DARWIN;
    if (platform.includes('linux')) return EXECUTABLE_OS.LINUX;

    return EXECUTABLE_OS.LINUX; // Default fallback
}

export function getPlatformLabel(os: string): string {
    switch (os) {
        case EXECUTABLE_OS.WINDOWS:
            return 'Windows';
        case EXECUTABLE_OS.DARWIN:
            return 'macOS';
        case EXECUTABLE_OS.LINUX:
            return 'Linux';
        default:
            return os;
    }
}

export function isMacOS(): boolean {
    return getCurrentOS() === EXECUTABLE_OS.DARWIN;
}