import { createGlobalState, useStorage } from '@vueuse/core';
import { computed, type ComputedRef, type Ref, type ShallowRef, shallowRef } from 'vue';

export const Pages = {
  HOME: 'home',
  ACTIVITY: 'activity',
  PLAYGROUND: 'playground',
  SETTINGS: 'settings',
} as const;

export type Pages = (typeof Pages)[keyof typeof Pages];

export type CatalogSource = 'mirror' | 'discord';

export interface AppSettings {
  autoRefreshCatalog: boolean;
  catalogSource: CatalogSource;
  autoCheckUpdates: boolean;
}

export interface AppLogObject {
  type: 'info' | 'error' | 'warning' | 'debug';
  message: string;
  timestamp: Date;
}

export interface UseGlobalStateReturn {
  page: ShallowRef<Pages>;
  count: ShallowRef<number>;
  doubleCount: ComputedRef<number>;
  setPage: (newPage: Pages) => void;
  increment: () => void;
  logs: ShallowRef<AppLogObject[]>;
  addLog: {
    (type: 'info' | 'error' | 'warning' | 'debug', newLog: string): void;
    (newLog: string): void;
  };
  clearLogs: () => void;
  activeGameName: ShallowRef<string | null>;
  setActiveGameName: (name: string | null) => void;
  settings: Ref<AppSettings>;
}

export const useGlobalState = createGlobalState(() => {
  const page = shallowRef<Pages>(Pages.HOME);
  const logs = shallowRef<AppLogObject[]>([]);
  const count = shallowRef(0);
  const activeGameName = shallowRef<string | null>(null);

  const settings = useStorage<AppSettings>(
    'dqc-settings-v1',
    {
      autoRefreshCatalog: true,
      catalogSource: 'mirror',
      autoCheckUpdates: true,
    },
    undefined,
    { mergeDefaults: true },
  );

  const doubleCount = computed(() => count.value * 2);

  function increment() {
    count.value++;
  }

  function setPage(newPage: Pages) {
    page.value = newPage;
  }

  function setActiveGameName(name: string | null) {
    activeGameName.value = name;
  }

  const MAX_LOG_ENTRIES = 200;

  function addLog(type: string | 'info' | 'error' | 'warning' | 'debug', newLog?: string) {
    if (!newLog) {
      newLog = type;
      type = 'info';
    }
    const next = [
      ...logs.value,
      {
        type: type as 'info' | 'error' | 'warning' | 'debug',
        message: `${newLog}`,
        timestamp: new Date(),
      },
    ];
    logs.value = next.length > MAX_LOG_ENTRIES ? next.slice(next.length - MAX_LOG_ENTRIES) : next;
  }

  function clearLogs() {
    logs.value = [];
  }

  return {
    page,
    count,
    doubleCount,
    setPage,
    increment,
    logs,
    addLog,
    clearLogs,
    activeGameName,
    setActiveGameName,
    settings,
  } as UseGlobalStateReturn;
});
