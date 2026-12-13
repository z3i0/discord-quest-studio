import { tryOnMounted } from '@vueuse/core';
import { shallowRef, watch } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { useGlobalState } from './app-state';

interface CatalogLoadResult {
  count: number;
  source: string;
}

export function useFetchGameList() {
  const { addLog, settings } = useGlobalState();

  const gameCount = shallowRef(0);
  const fetchError = shallowRef<string | null>(null);
  const isLoadingBundled = shallowRef(false);
  const isLoadingGH = shallowRef(false);
  const isLoadingDiscord = shallowRef(false);
  const allFetchDone = shallowRef(false);

  let timeoutId: ReturnType<typeof setTimeout> | null = null;
  let deferredRefreshId: ReturnType<typeof setTimeout> | null = null;

  async function initLocalCatalog() {
    isLoadingBundled.value = true;
    try {
      const result = await invoke<CatalogLoadResult>('init_gamelist');
      gameCount.value = result.count;
      if (result.source === 'cache') {
        addLog(`Loaded cached game list from disk (${result.count} entries).`);
      } else if (result.source === 'bundled') {
        addLog(`Loaded bundled game list (${result.count} entries).`);
      }
    } catch {
      addLog('error', 'Error loading local game list.');
    } finally {
      isLoadingBundled.value = false;
    }
  }

  async function refreshFromSource(source: 'mirror' | 'discord'): Promise<boolean> {
    const loadingRef = source === 'discord' ? isLoadingDiscord : isLoadingGH;
    const label = source === 'discord' ? 'Discord API' : 'GitHub mirror';
    loadingRef.value = true;
    addLog(`Fetching game list from ${label}...`);

    try {
      const result = await invoke<CatalogLoadResult>('refresh_gamelist', { source });
      if (result.count > 0) {
        gameCount.value = result.count;
        addLog(`Updated game list from ${label} (${result.count} entries).`);
        return true;
      }
      return false;
    } catch {
      addLog('error', `Error fetching game list from ${label}.`);
      return false;
    } finally {
      loadingRef.value = false;
    }
  }

  async function refreshOnlineGameList() {
    fetchError.value = null;
    const preferDiscord = settings.value.catalogSource === 'discord';
    const primary: 'mirror' | 'discord' = preferDiscord ? 'discord' : 'mirror';
    const fallback: 'mirror' | 'discord' = preferDiscord ? 'mirror' : 'discord';

    const okPrimary = await refreshFromSource(primary);
    if (!okPrimary) {
      addLog(
        'warning',
        `${primary === 'discord' ? 'Discord API' : 'GitHub mirror'} unavailable, trying ${fallback === 'discord' ? 'Discord API' : 'GitHub mirror'}...`,
      );
      const okFallback = await refreshFromSource(fallback);
      if (!okFallback) {
        fetchError.value = 'Could not reach online catalog. Using local copy.';
        addLog('error', 'Failed to refresh game list online; continuing with local copy.');
      }
    }

    timeoutId = setTimeout(() => {
      allFetchDone.value = true;
    }, 1500);
  }

  async function fetchGameList(forceOnline = true, deferOnline = false) {
    allFetchDone.value = false;
    if (timeoutId) {
      clearTimeout(timeoutId);
      timeoutId = null;
    }
    if (deferredRefreshId) {
      clearTimeout(deferredRefreshId);
      deferredRefreshId = null;
    }

    if (gameCount.value === 0) {
      await initLocalCatalog();
    }

    if (forceOnline) {
      if (deferOnline) {
        deferredRefreshId = setTimeout(() => {
          deferredRefreshId = null;
          void refreshOnlineGameList();
        }, 1000);
      } else {
        void refreshOnlineGameList();
      }
    } else {
      allFetchDone.value = true;
    }
  }

  watch(allFetchDone, (newVal) => {
    if (newVal && timeoutId) {
      clearTimeout(timeoutId);
      timeoutId = null;
    }
  });

  tryOnMounted(async () => {
    await fetchGameList(settings.value.autoRefreshCatalog, true);
  });

  return {
    gameCount,
    fetchError,
    fetchGameList,
    isLoadingGH,
    isLoadingDiscord,
    isLoadingBundled,
    allFetchDone,
  };
}
