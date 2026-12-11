import { computed, ref, shallowRef } from 'vue';
import { createGlobalState } from '@vueuse/core';
import { getVersion } from '@tauri-apps/api/app';
import { check, type Update } from '@tauri-apps/plugin-updater';
import { relaunch } from '@tauri-apps/plugin-process';
import { openUrl } from '@tauri-apps/plugin-opener';
import { toast } from 'vue-sonner';
import { Pages, useGlobalState } from '@/composables/app-state';

export type UpdaterStatus =
  | 'idle'
  | 'checking'
  | 'available'
  | 'downloading'
  | 'installing'
  | 'up-to-date'
  | 'error';

export const GITHUB_RELEASES_URL =
  'https://github.com/z3i0/discord-quest-studio/releases/latest';

export const useAppUpdater = createGlobalState(() => {
  const { addLog, setPage } = useGlobalState();

  const currentVersion = ref<string>('...');
  const status = ref<UpdaterStatus>('idle');
  const pendingUpdate = shallowRef<Update | null>(null);
  const availableVersion = ref<string | null>(null);
  const releaseNotes = ref<string | null>(null);
  const releaseDate = ref<string | null>(null);
  const downloadedBytes = ref(0);
  const totalBytes = ref(0);
  const errorMessage = ref<string | null>(null);
  const lastCheckedAt = ref<Date | null>(null);

  let versionLoaded = false;

  const downloadProgress = computed(() => {
    if (totalBytes.value <= 0) return null;
    return Math.min(100, Math.round((downloadedBytes.value / totalBytes.value) * 100));
  });

  const hasUpdate = computed(
    () =>
      status.value === 'available' ||
      status.value === 'downloading' ||
      status.value === 'installing',
  );

  async function loadCurrentVersion() {
    if (versionLoaded) return currentVersion.value;
    try {
      currentVersion.value = await getVersion();
      versionLoaded = true;
    } catch {
      currentVersion.value = 'dev';
    }
    return currentVersion.value;
  }

  async function checkForUpdates(options?: { silent?: boolean }) {
    const silent = options?.silent ?? false;
    if (status.value === 'checking' || status.value === 'downloading' || status.value === 'installing') {
      return;
    }

    await loadCurrentVersion();
    status.value = 'checking';
    errorMessage.value = null;

    try {
      const update = await check();
      lastCheckedAt.value = new Date();

      if (update) {
        pendingUpdate.value = update;
        availableVersion.value = update.version;
        releaseNotes.value = update.body ?? null;
        releaseDate.value = update.date ?? null;
        status.value = 'available';
        addLog('info', `Update v${update.version} is available (current v${currentVersion.value})`);

        toast.info(`Update v${update.version} available`, {
          description: 'A new version is ready to download and install.',
          action: {
            label: 'View',
            onClick: () => setPage(Pages.SETTINGS),
          },
        });
      } else {
        pendingUpdate.value = null;
        availableVersion.value = null;
        releaseNotes.value = null;
        releaseDate.value = null;
        status.value = 'up-to-date';
        addLog('info', `App is up to date (v${currentVersion.value})`);

        if (!silent) {
          toast.success('You are up to date', {
            description: `Running latest version v${currentVersion.value}.`,
          });
        }
      }
    } catch (error) {
      const msg = error instanceof Error ? error.message : String(error);
      status.value = 'error';
      errorMessage.value = msg;
      addLog('error', `Update check failed: ${msg}`);

      if (!silent) {
        toast.error('Failed to check for updates', {
          description: msg,
        });
      }
    }
  }

  async function downloadAndInstall() {
    const update = pendingUpdate.value;
    if (!update || status.value === 'downloading' || status.value === 'installing') {
      return;
    }

    status.value = 'downloading';
    downloadedBytes.value = 0;
    totalBytes.value = 0;
    errorMessage.value = null;

    try {
      addLog('info', `Downloading update v${update.version}...`);

      await update.downloadAndInstall((event) => {
        switch (event.event) {
          case 'Started':
            totalBytes.value = event.data.contentLength ?? 0;
            downloadedBytes.value = 0;
            break;
          case 'Progress':
            downloadedBytes.value += event.data.chunkLength;
            break;
          case 'Finished':
            status.value = 'installing';
            addLog('info', `Update v${update.version} downloaded. Installing and restarting...`);
            break;
        }
      });

      toast.success(`Updated to v${update.version}`, {
        description: 'Restarting application...',
      });
      await relaunch();
    } catch (error) {
      const msg = error instanceof Error ? error.message : String(error);
      status.value = 'error';
      errorMessage.value = msg;
      addLog('error', `Update installation failed: ${msg}`);
      toast.error('Update failed', {
        description: msg,
      });
    }
  }

  async function openReleasesPage() {
    try {
      await openUrl(GITHUB_RELEASES_URL);
    } catch (error) {
      const msg = error instanceof Error ? error.message : String(error);
      toast.error('Could not open GitHub Releases', { description: msg });
    }
  }

  return {
    currentVersion,
    status,
    availableVersion,
    releaseNotes,
    releaseDate,
    downloadedBytes,
    totalBytes,
    downloadProgress,
    errorMessage,
    lastCheckedAt,
    hasUpdate,
    loadCurrentVersion,
    checkForUpdates,
    downloadAndInstall,
    openReleasesPage,
  };
});
