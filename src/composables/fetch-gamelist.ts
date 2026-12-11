import { Game } from '@/types/types';
import { tryOnMounted, useAsyncState } from '@vueuse/core';
import { ref, watch } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { useGlobalState } from './app-state';

export function useFetchGameList() {
  const { addLog, settings } = useGlobalState();

  async function fetchGameListGHMirror() {
    addLog('Fetching game list from GitHub mirror...');
    const response = await invoke('fetch_gamelist_gh_mirror');
    return response as Game[] | unknown[] | undefined;
  }

  async function fetchGameListFromDiscord() {
    addLog('Fetching game list directly from Discord...');
    const response = await invoke('fetch_gamelist_from_discord');
    return response as Game[] | unknown[] | undefined;
  }

  async function loadCachedOrBundledGameList(): Promise<Game[]> {
    try {
      const cached = await invoke('load_cached_gamelist');
      if (isValidGameList(cached)) {
        addLog('Loaded cached game list from disk (' + (cached as Game[]).length + ' entries).');
        return cached as Game[];
      }
    } catch {
      // Cache does not exist yet — fall back to bundled list
    }

    addLog('Loading bundled game list...');
    const bundled = await import('../assets/gamelist.json').then((res) => res.default);
    return bundled as Game[];
  }

  const {
    state: gameListGHMirror,
    error: errorGH,
    isReady: isReadyGH,
    execute: executeGH,
    isLoading: isLoadingGH,
  } = useAsyncState<Game[] | unknown[] | undefined>(fetchGameListGHMirror, [], {
    immediate: false,
    resetOnExecute: true,
  });

  const {
    state: gameListFromDiscord,
    error: errorDiscord,
    isReady: isReadyDiscord,
    execute: executeDiscord,
    isLoading: isLoadingDiscord,
  } = useAsyncState(fetchGameListFromDiscord, [], {
    immediate: false,
    resetOnExecute: true,
  });

  const {
    state: bundledGameList,
    isReady: isReadyBundled,
    execute: executeBundled,
    isLoading: isLoadingBundled,
  } = useAsyncState<Game[]>(loadCachedOrBundledGameList, [], {
    immediate: false,
    resetOnExecute: true,
  });

  const fetchError = ref<string | null>(null);
  const gameDB = ref<Game[]>([]);
  const allFetchDone = ref(false);

  function isValidGameList(data: any): boolean {
    return (
      Array.isArray(data) &&
      data[0] &&
      'aliases' in data[0] &&
      'name' in data[0] &&
      'executables' in data[0]
    );
  }

  let timeoutId: ReturnType<typeof setTimeout> | null = null;

  async function refreshOnlineGameList() {
    fetchError.value = null;
    const preferDiscord = settings.value.catalogSource === 'discord';

    const primary = preferDiscord
      ? { run: executeDiscord, data: gameListFromDiscord, err: errorDiscord, label: 'Discord API' }
      : { run: executeGH, data: gameListGHMirror, err: errorGH, label: 'GitHub mirror' };

    const fallback = preferDiscord
      ? { run: executeGH, data: gameListGHMirror, err: errorGH, label: 'GitHub mirror' }
      : { run: executeDiscord, data: gameListFromDiscord, err: errorDiscord, label: 'Discord API' };

    try {
      await primary.run();
    } catch {
      addLog('error', `Error fetching game list from ${primary.label}.`);
    }

    if (primary.data.value && primary.data.value.length > 0 && isValidGameList(primary.data.value)) {
      gameDB.value = primary.data.value as Game[];
      addLog(`Updated game list from ${primary.label} (${primary.data.value.length} entries).`);
    } else {
      if (primary.err.value) {
        addLog('warning', `${primary.label} unavailable, trying ${fallback.label}...`);
      }
      try {
        await fallback.run();
      } catch {
        addLog('error', `Error fetching game list from ${fallback.label}.`);
      }

      if (fallback.data.value && fallback.data.value.length > 0 && isValidGameList(fallback.data.value)) {
        gameDB.value = fallback.data.value as Game[];
        addLog(`Updated game list from ${fallback.label} (${fallback.data.value.length} entries).`);
      } else {
        fetchError.value = 'Could not reach online catalog. Using local copy.';
        addLog('error', 'Failed to refresh game list online; continuing with local copy.');
      }
    }

    timeoutId = setTimeout(() => {
      allFetchDone.value = true;
    }, 1500);
  }

  async function fetchGameList(forceOnline = true) {
    allFetchDone.value = false;
    if (timeoutId) {
      clearTimeout(timeoutId);
      timeoutId = null;
    }

    if (gameDB.value.length === 0) {
      try {
        await executeBundled();
        if (bundledGameList.value.length > 0 && isValidGameList(bundledGameList.value)) {
          gameDB.value = bundledGameList.value;
        }
      } catch {
        addLog('error', 'Error loading local game list.');
      }
    }

    if (forceOnline) {
      void refreshOnlineGameList();
    } else {
      allFetchDone.value = true;
    }
  }

  watch(allFetchDone, (newVal) => {
    if (newVal && timeoutId) {
      clearTimeout(timeoutId);
    }
  });

  tryOnMounted(async () => {
    await fetchGameList(settings.value.autoRefreshCatalog);
  });

  return {
    gameListGHMirror,
    gameListFromDiscord,
    bundledGameList,
    fetchError,
    isReadyGH,
    isReadyDiscord,
    isReadyBundled,
    gameDB,
    fetchGameList,
    isLoadingGH,
    isLoadingDiscord,
    isLoadingBundled,
    allFetchDone,
  };
}
