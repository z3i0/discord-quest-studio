<script setup lang="ts">
import { onMounted, ref } from 'vue';
import { useColorMode } from '@vueuse/core';
import { invoke } from '@tauri-apps/api/core';
import { toast } from 'vue-sonner';
import {
  CheckCircle2Icon,
  DatabaseIcon,
  DownloadIcon,
  ExternalLinkIcon,
  FolderIcon,
  HardDriveIcon,
  InfoIcon,
  MonitorIcon,
  MoonIcon,
  RefreshCwIcon,
  SunIcon,
  TerminalIcon,
  Trash2Icon,
} from '@lucide/vue';
import { Pages, useGlobalState, type CatalogSource } from '@/composables/app-state';
import { useAppUpdater } from '@/composables/app-updater';
import { getCurrentOS, getPlatformLabel } from '@/constants/constants';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
  AlertDialogTrigger,
} from '@/components/ui/alert-dialog';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import {
  Card,
  CardAction,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from '@/components/ui/card';
import {
  Field,
  FieldContent,
  FieldDescription,
  FieldGroup,
  FieldLabel,
} from '@/components/ui/field';
import { Separator } from '@/components/ui/separator';
import { Spinner } from '@/components/ui/spinner';
import { Switch } from '@/components/ui/switch';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';

interface StorageInfo {
  games_dir: string;
  cache_path: string;
  cache_exists: boolean;
  platform: string;
}

const { settings, setPage, addLog } = useGlobalState();
const {
  currentVersion,
  status: updateStatus,
  availableVersion,
  releaseNotes,
  downloadProgress,
  errorMessage: updateError,
  hasUpdate,
  loadCurrentVersion,
  checkForUpdates,
  downloadAndInstall,
  openReleasesPage,
} = useAppUpdater();
const colorMode = useColorMode({ initialValue: 'dark' });

const platformLabel = getPlatformLabel(getCurrentOS());
const storageInfo = ref<StorageInfo | null>(null);
const isLoadingStorage = ref(false);
const isClearingCache = ref(false);
const isClearingGames = ref(false);

async function loadStorageInfo() {
  isLoadingStorage.value = true;
  try {
    storageInfo.value = await invoke<StorageInfo>('get_storage_info');
  } catch (error) {
    const msg = error instanceof Error ? error.message : String(error);
    addLog('error', `Failed to load storage info: ${msg}`);
  } finally {
    isLoadingStorage.value = false;
  }
}

function handleThemeChange(value: unknown) {
  if (value === 'light' || value === 'dark' || value === 'auto') {
    colorMode.value = value;
  }
}

function handleSourceChange(value: unknown) {
  if (value === 'mirror' || value === 'discord') {
    settings.value.catalogSource = value as CatalogSource;
    toast.success(`Catalog source set to ${value === 'mirror' ? 'GitHub Mirror' : 'Discord API'}`);
  }
}

async function handleClearCache() {
  isClearingCache.value = true;
  try {
    await invoke('clear_gamelist_cache');
    addLog('info', 'Cleared local game catalog cache');
    toast.success('Local catalog cache cleared');
    await loadStorageInfo();
  } catch (error) {
    const msg = error instanceof Error ? error.message : String(error);
    toast.error('Failed to clear cache', { description: msg });
  } finally {
    isClearingCache.value = false;
  }
}

async function handleClearDummyGames() {
  isClearingGames.value = true;
  try {
    await invoke('clear_dummy_games');
    addLog('info', 'Cleared dummy game executables folder');
    toast.success('Dummy games folder cleared');
    await loadStorageInfo();
  } catch (error) {
    const msg = error instanceof Error ? error.message : String(error);
    toast.error('Failed to clear dummy games', { description: msg });
  } finally {
    isClearingGames.value = false;
  }
}

onMounted(() => {
  void loadStorageInfo();
  void loadCurrentVersion();
});
</script>

<template>
  <div class="mx-auto flex w-full max-w-4xl flex-col gap-6 px-4 py-6 sm:px-6">
    <div class="flex flex-col gap-1">
      <h1 class="text-2xl font-semibold tracking-tight text-foreground">
        Settings
      </h1>
      <p class="text-sm text-muted-foreground">
        Manage appearance, game catalog syncing, and local runner storage.
      </p>
    </div>

    <Tabs default-value="general" class="flex flex-col gap-4">
      <TabsList class="w-full sm:w-fit">
        <TabsTrigger value="general" class="flex-1 sm:flex-initial">
          General
        </TabsTrigger>
        <TabsTrigger value="storage" class="flex-1 sm:flex-initial">
          Storage
        </TabsTrigger>
        <TabsTrigger value="about" class="flex-1 sm:flex-initial">
          About
        </TabsTrigger>
      </TabsList>

      <!-- General Tab -->
      <TabsContent value="general" class="flex flex-col gap-4">
        <Card>
          <CardHeader>
            <CardTitle>Appearance</CardTitle>
            <CardDescription>
              Choose how Discord Quest Studio looks on your device.
            </CardDescription>
          </CardHeader>
          <CardContent>
            <FieldGroup>
              <Field orientation="responsive">
                <FieldContent>
                  <FieldLabel>Theme</FieldLabel>
                  <FieldDescription>
                    Switch between light, dark, or match your system preference.
                  </FieldDescription>
                </FieldContent>
                <ToggleGroup
                  type="single"
                  variant="outline"
                  :model-value="colorMode"
                  @update:model-value="handleThemeChange"
                >
                  <ToggleGroupItem value="light" aria-label="Light theme">
                    <SunIcon />
                    Light
                  </ToggleGroupItem>
                  <ToggleGroupItem value="dark" aria-label="Dark theme">
                    <MoonIcon />
                    Dark
                  </ToggleGroupItem>
                  <ToggleGroupItem value="auto" aria-label="System theme">
                    <MonitorIcon />
                    System
                  </ToggleGroupItem>
                </ToggleGroup>
              </Field>
            </FieldGroup>
          </CardContent>
        </Card>

        <Card>
          <CardHeader>
            <CardTitle>Game Catalog</CardTitle>
            <CardDescription>
              Control how and where the verified Discord game list is fetched.
            </CardDescription>
          </CardHeader>
          <CardContent>
            <FieldGroup>
              <Field orientation="horizontal">
                <FieldContent>
                  <FieldLabel for="auto-refresh-catalog">
                    Auto-refresh on startup
                  </FieldLabel>
                  <FieldDescription>
                    Load instantly from local cache, then update in the background when the app opens.
                  </FieldDescription>
                </FieldContent>
                <Switch
                  id="auto-refresh-catalog"
                  :model-value="settings.autoRefreshCatalog"
                  @update:model-value="(val: boolean) => (settings.autoRefreshCatalog = val)"
                />
              </Field>

              <Separator />

              <Field orientation="responsive">
                <FieldContent>
                  <FieldLabel>Preferred source</FieldLabel>
                  <FieldDescription>
                    Primary endpoint used when refreshing the detectable games list.
                  </FieldDescription>
                </FieldContent>
                <ToggleGroup
                  type="single"
                  variant="outline"
                  :model-value="settings.catalogSource"
                  @update:model-value="handleSourceChange"
                >
                  <ToggleGroupItem value="mirror">
                    GitHub Mirror
                  </ToggleGroupItem>
                  <ToggleGroupItem value="discord">
                    Discord API
                  </ToggleGroupItem>
                </ToggleGroup>
              </Field>
            </FieldGroup>
          </CardContent>
        </Card>

        <Card>
          <CardHeader>
            <CardTitle class="flex items-center gap-2">
              <DownloadIcon class="size-4 text-muted-foreground" />
              App Updates
            </CardTitle>
            <CardDescription>
              Automatic updates delivered from GitHub Releases.
            </CardDescription>
            <CardAction>
              <Badge variant="outline">v{{ currentVersion }}</Badge>
            </CardAction>
          </CardHeader>
          <CardContent class="flex flex-col gap-4">
            <FieldGroup>
              <Field orientation="horizontal">
                <FieldContent>
                  <FieldLabel for="auto-check-updates">
                    Check for updates on startup
                  </FieldLabel>
                  <FieldDescription>
                    Automatically check GitHub Releases for new versions when the app opens.
                  </FieldDescription>
                </FieldContent>
                <Switch
                  id="auto-check-updates"
                  :model-value="settings.autoCheckUpdates"
                  @update:model-value="(val: boolean) => (settings.autoCheckUpdates = val)"
                />
              </Field>
            </FieldGroup>

            <Separator />

            <Alert v-if="updateStatus === 'error' && updateError" variant="destructive">
              <AlertTitle>Update check failed</AlertTitle>
              <AlertDescription class="break-words">
                {{ updateError }}
              </AlertDescription>
            </Alert>

            <div
              v-else-if="hasUpdate"
              class="flex flex-col gap-3 rounded-lg border border-border bg-muted/40 p-4"
            >
              <div class="flex flex-wrap items-center justify-between gap-2">
                <div class="flex items-center gap-2">
                  <span class="text-sm font-semibold text-foreground">
                    Version {{ availableVersion }} is available
                  </span>
                  <Badge>New</Badge>
                </div>
                <span
                  v-if="updateStatus === 'downloading' && downloadProgress !== null"
                  class="font-mono text-xs text-muted-foreground"
                >
                  {{ downloadProgress }}%
                </span>
              </div>

              <p
                v-if="releaseNotes"
                class="max-h-32 overflow-y-auto whitespace-pre-wrap text-xs text-muted-foreground"
              >
                {{ releaseNotes }}
              </p>

              <div
                v-if="updateStatus === 'downloading' || updateStatus === 'installing'"
                class="h-2 w-full overflow-hidden rounded-full bg-secondary"
              >
                <div
                  class="h-full bg-primary transition-all duration-200"
                  :style="{ width: `${downloadProgress ?? 100}%` }"
                />
              </div>

              <div class="flex flex-wrap items-center gap-2">
                <Button
                  size="sm"
                  :disabled="updateStatus === 'downloading' || updateStatus === 'installing'"
                  @click="downloadAndInstall"
                >
                  <Spinner
                    v-if="updateStatus === 'downloading' || updateStatus === 'installing'"
                    data-icon="inline-start"
                  />
                  <DownloadIcon v-else data-icon="inline-start" />
                  {{
                    updateStatus === 'installing'
                      ? 'Installing & Restarting...'
                      : updateStatus === 'downloading'
                        ? `Downloading${downloadProgress !== null ? ` (${downloadProgress}%)` : '...'}`
                        : 'Download & Install'
                  }}
                </Button>
                <Button variant="outline" size="sm" @click="openReleasesPage">
                  <ExternalLinkIcon data-icon="inline-start" />
                  Release Notes
                </Button>
              </div>
            </div>

            <div
              v-else-if="updateStatus === 'up-to-date'"
              class="flex items-center gap-2 text-sm text-muted-foreground"
            >
              <CheckCircle2Icon class="size-4 text-primary" />
              <span>You are running the latest version (v{{ currentVersion }}).</span>
            </div>

            <div class="flex flex-wrap items-center gap-2">
              <Button
                variant="outline"
                size="sm"
                :disabled="
                  updateStatus === 'checking' ||
                  updateStatus === 'downloading' ||
                  updateStatus === 'installing'
                "
                @click="checkForUpdates({ silent: false })"
              >
                <Spinner v-if="updateStatus === 'checking'" data-icon="inline-start" />
                <RefreshCwIcon v-else data-icon="inline-start" />
                {{ updateStatus === 'checking' ? 'Checking...' : 'Check for Updates' }}
              </Button>
              <Button variant="ghost" size="sm" @click="openReleasesPage">
                <ExternalLinkIcon data-icon="inline-start" />
                GitHub Releases
              </Button>
            </div>
          </CardContent>
        </Card>
      </TabsContent>

      <!-- Storage Tab -->
      <TabsContent value="storage" class="flex flex-col gap-4">
        <Card>
          <CardHeader>
            <CardTitle class="flex items-center gap-2">
              <HardDriveIcon class="size-4 text-muted-foreground" />
              Local Paths
            </CardTitle>
            <CardDescription>
              Where dummy runners and cached game lists are stored on {{ platformLabel }}.
            </CardDescription>
            <CardAction>
              <Button
                variant="outline"
                size="sm"
                :disabled="isLoadingStorage"
                @click="loadStorageInfo"
              >
                <Spinner v-if="isLoadingStorage" data-icon="inline-start" />
                <RefreshCwIcon v-else data-icon="inline-start" />
                Refresh
              </Button>
            </CardAction>
          </CardHeader>

          <CardContent class="flex flex-col gap-3">
            <div class="flex flex-col gap-1 rounded-lg border border-border bg-muted/30 p-3">
              <div class="flex items-center gap-2 text-xs font-medium text-foreground">
                <FolderIcon class="size-3.5 text-muted-foreground" />
                Dummy Games Directory
              </div>
              <p class="break-all font-mono text-xs text-muted-foreground">
                {{ storageInfo?.games_dir || 'Loading...' }}
              </p>
            </div>

            <div class="flex flex-col gap-1 rounded-lg border border-border bg-muted/30 p-3">
              <div class="flex items-center justify-between gap-2">
                <span class="flex items-center gap-2 text-xs font-medium text-foreground">
                  <DatabaseIcon class="size-3.5 text-muted-foreground" />
                  Catalog Cache File
                </span>
                <Badge :variant="storageInfo?.cache_exists ? 'default' : 'secondary'">
                  {{ storageInfo?.cache_exists ? 'Cached' : 'Not cached' }}
                </Badge>
              </div>
              <p class="break-all font-mono text-xs text-muted-foreground">
                {{ storageInfo?.cache_path || 'Loading...' }}
              </p>
            </div>
          </CardContent>
        </Card>

        <Card>
          <CardHeader>
            <CardTitle>Maintenance</CardTitle>
            <CardDescription>
              Free disk space or reset cached game catalog data.
            </CardDescription>
          </CardHeader>
          <CardContent class="flex flex-col gap-3 sm:flex-row sm:flex-wrap">
            <Button
              variant="outline"
              :disabled="isClearingCache || !storageInfo?.cache_exists"
              @click="handleClearCache"
            >
              <Spinner v-if="isClearingCache" data-icon="inline-start" />
              <Trash2Icon v-else data-icon="inline-start" />
              Clear Catalog Cache
            </Button>

            <AlertDialog>
              <AlertDialogTrigger as-child>
                <Button variant="destructive" :disabled="isClearingGames">
                  <Spinner v-if="isClearingGames" data-icon="inline-start" />
                  <Trash2Icon v-else data-icon="inline-start" />
                  Clear Dummy Games
                </Button>
              </AlertDialogTrigger>
              <AlertDialogContent>
                <AlertDialogHeader>
                  <AlertDialogTitle>Clear dummy games folder?</AlertDialogTitle>
                  <AlertDialogDescription>
                    This deletes all generated dummy game executables in your games folder. Stop any running games first. They will be recreated automatically the next time you click Play.
                  </AlertDialogDescription>
                </AlertDialogHeader>
                <AlertDialogFooter>
                  <AlertDialogCancel>Cancel</AlertDialogCancel>
                  <AlertDialogAction @click="handleClearDummyGames">
                    Clear folder
                  </AlertDialogAction>
                </AlertDialogFooter>
              </AlertDialogContent>
            </AlertDialog>
          </CardContent>
        </Card>
      </TabsContent>

      <!-- About Tab -->
      <TabsContent value="about" class="flex flex-col gap-4">
        <Card>
          <CardHeader>
            <CardTitle class="flex items-center gap-2">
              <InfoIcon class="size-4 text-muted-foreground" />
              Discord Quest Studio
            </CardTitle>
            <CardDescription>
              Cross-platform desktop tool for completing Discord Quests without installing full games.
            </CardDescription>
          </CardHeader>
          <CardContent class="flex flex-col gap-4">
            <div class="flex flex-wrap gap-2">
              <Badge variant="secondary">Windows</Badge>
              <Badge variant="secondary">macOS</Badge>
              <Badge variant="secondary">Linux</Badge>
              <Badge variant="outline">Tauri v2</Badge>
              <Badge variant="outline">Rust</Badge>
              <Badge variant="outline">Vue 3</Badge>
              <Badge variant="outline">shadcn-vue</Badge>
            </div>

            <Separator />

            <div class="flex flex-col gap-2 sm:flex-row sm:items-center sm:justify-between">
              <p class="text-sm text-muted-foreground">
                Need to inspect IPC events or debug a game launch?
              </p>
              <Button variant="outline" size="sm" @click="setPage(Pages.PLAYGROUND)">
                <TerminalIcon data-icon="inline-start" />
                Open RPC &amp; Logs
              </Button>
            </div>
          </CardContent>
        </Card>
      </TabsContent>
    </Tabs>
  </div>
</template>
