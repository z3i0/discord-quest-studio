<script setup lang="ts">
import { computed, provide, ref, shallowRef, useTemplateRef } from 'vue';
import { onClickOutside, refDebounced } from '@vueuse/core';
import { useFuse } from '@vueuse/integrations/useFuse';
import type { UseFuseOptions } from '@vueuse/integrations';
import { invoke } from '@tauri-apps/api/core';
import { path } from '@tauri-apps/api';
import { emit } from '@tauri-apps/api/event';
import Fuse from 'fuse.js';
import { toast } from 'vue-sonner';
import {
  ActivityIcon,
  CheckCircle2Icon,
  Gamepad2Icon,
  MousePointerClickIcon,
  PlusIcon,
  RadioIcon,
  RefreshCwIcon,
  SearchIcon,
  Trash2Icon,
} from '@lucide/vue';
import { cn } from 'cn';
import { randomString } from '@/lib/random-string';
import { type Game, type GameActionsProvider, type GameExecutable } from '@/types/types';
import GameExecutables from '@/components/games/GameExecutables.vue';
import { GameActionsKey } from '@/constants/constants';
import { useFetchGameList } from '@/composables/fetch-gamelist';
import { useGlobalState } from '@/composables/app-state';
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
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
  Empty,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
} from '@/components/ui/empty';
import { Input } from '@/components/ui/input';
import { ScrollArea } from '@/components/ui/scroll-area';
import { Separator } from '@/components/ui/separator';
import { Spinner } from '@/components/ui/spinner';

const {
  gameDB,
  isLoadingBundled,
  isLoadingDiscord,
  isLoadingGH,
  fetchGameList,
} = useFetchGameList();

const { addLog, setActiveGameName } = useGlobalState();

const isRefreshing = computed(
  () => isLoadingGH.value || isLoadingDiscord.value || isLoadingBundled.value,
);

const searchResultContainerRef = useTemplateRef<HTMLElement>('searchResultContainerRef');
const isRpcDialogOpen = ref(false);
const isConnectedToRPC = ref(false);
const isConnecting = ref(false);

const searchQuery = shallowRef('');
const debouncedSearchQuery = refDebounced(searchQuery, 200);
const searchResultsIsOpen = ref(false);

const currentlyPlaying = ref<string | null>(null);

onClickOutside(searchResultContainerRef, () => {
  searchResultsIsOpen.value = false;
});

const COPYRIGHT_SYMBOL = '\u00A9';
const TRADEMARK_SYMBOL = '\u2122';
const REGISTERED_SYMBOL = '\u00AE';
const ignoredSymbols = [COPYRIGHT_SYMBOL, TRADEMARK_SYMBOL, REGISTERED_SYMBOL];
const ignoredSymbolsRegex = new RegExp(`[${ignoredSymbols.join('')}]`, 'g');

const fuseOptions = computed<UseFuseOptions<Game>>(() => ({
  fuseOptions: {
    keys: [
      { name: 'name', weight: 0.7 },
      { name: 'aliases', weight: 0.2 },
      { name: 'executables.name', weight: 0.1 },
    ],
    getFn: (obj: any, keyPath: string[] | string) => {
      const value = Fuse.config.getFn(obj, keyPath);
      return typeof value === 'string'
        ? value.replace(ignoredSymbolsRegex, '')
        : value;
    },
    isCaseSensitive: false,
    threshold: 0.45,
    includeScore: true,
    includeMatches: false,
  },
  resultLimit: 12,
  matchAllWhenSearchEmpty: false,
}));

const { results: searchResults } = useFuse(debouncedSearchQuery, gameDB, fuseOptions);

const gameList = ref<Game[]>([]);
const selectedGameId = ref<string | null | undefined>(null);

const selectedGame = computed(() => {
  if (!selectedGameId.value) return null;
  return gameList.value.find((g) => g.uid === selectedGameId.value) || null;
});

const currentlyPlayingGame = computed(() => {
  if (!currentlyPlaying.value) return null;
  return gameList.value.find((g) => g.id === currentlyPlaying.value) || null;
});

function openSearchResults() {
  searchResultsIsOpen.value = true;
}

function addGameToList(game: Game) {
  const existing = gameList.value.find((g) => g.id === game.id);
  if (existing) {
    selectedGameId.value = existing.uid;
    searchResultsIsOpen.value = false;
    return;
  }

  const newUid = randomString();
  gameList.value.push({
    uid: newUid,
    ...game,
  });
  selectedGameId.value = newUid;
  searchResultsIsOpen.value = false;
  toast.success(`Added ${game.name}`);
}

function removeGameFromList(game: Game) {
  const gameId = game.uid;
  gameList.value = gameList.value.filter((g) => g.uid !== gameId);
  if (selectedGame.value?.uid === gameId) {
    selectedGameId.value = gameList.value[0]?.uid ?? null;
  }
}

function selectGame(game: Game) {
  selectedGameId.value = game.uid;
  searchResultsIsOpen.value = false;
}

function canPlayGame(game: Game | null) {
  if (!game) return false;
  return (game.is_installed && !game.is_running) ?? false;
}

function isExecutableRunning(executable: GameExecutable) {
  return executable.is_running ?? false;
}

function isGameExecutableInstalled(executable: GameExecutable) {
  return executable.is_installed ?? false;
}

function isGameInstalled(game: Game | null) {
  if (!game) return false;
  return game.is_installed ?? false;
}

async function createDummyGame(game: Game | null, executable: GameExecutable) {
  if (!game) return false;
  const gameToInstall = gameList.value.find((g) => g.uid === game.uid);
  const executableItem = gameToInstall?.executables.find((exe) => exe.name === executable.name);

  if (gameToInstall && executableItem) {
    const payload = {
      path: executable.path,
      executable_name: executable.filename,
      path_len: executable.segments,
      app_id: Number(gameToInstall.id),
      display_name: gameToInstall.name,
    };

    try {
      await invoke('create_fake_game', payload);
      gameToInstall.is_installed = true;
      executableItem.is_installed = true;
      return true;
    } catch (error) {
      const errorMessage = error instanceof Error ? error.message : String(error);
      addLog('error', `Failed to create dummy game: ${errorMessage}`);
      toast.error('Failed to prepare game runner', { description: errorMessage });
      return false;
    }
  }
  return false;
}

async function installAndPlay({ game, executable }: { game: Game; executable: GameExecutable }) {
  if (!game) return;
  const gameCreated = await createDummyGame(game, executable);
  if (gameCreated) {
    await playGame({ game, executable });
  }
}

async function playGame({ game, executable }: { game: Game; executable: GameExecutable }) {
  if (!game) return;
  try {
    addLog('info', `Playing game: ${game.name}`);
    addLog('info', `Executable: ${executable.name}`);
    currentlyPlaying.value = game.id;

    const gameToPlay = gameList.value.find((g) => g.uid === game.uid);
    const executableItem = gameToPlay?.executables.find((exe) => exe.name === executable.name);

    if (gameToPlay && executableItem) {
      const payload = {
        name: game.name,
        path: executable.path,
        executable_name: executable.filename,
        path_len: executable.segments,
        app_id: Number(gameToPlay.id),
        exec_path: await path.join(executable.path!, executable.filename!),
      };
      await invoke('run_background_process', payload);
      gameToPlay.is_running = true;
      executableItem.is_running = true;
      setActiveGameName(game.name);
      toast.success(`Started ${game.name}`, {
        description: executable.filename,
      });
    }
  } catch (error) {
    const errorMessage = error instanceof Error ? error.message : String(error);
    addLog('error', `Failed to launch game: ${errorMessage}`);
    toast.error('Failed to launch game', { description: errorMessage });
  }
}

async function stopPlaying({ game, executable }: { game: Game; executable: GameExecutable }) {
  if (!game) return;
  currentlyPlaying.value = null;

  const gameToPlay = gameList.value.find((g) => g.uid === game.uid);
  const executableItem = gameToPlay?.executables.find((exe) => exe.name === executable.name);

  if (gameToPlay && executableItem) {
    try {
      await invoke('stop_process', {
        exec_name: executable.filename!,
      });
      addLog('info', `Stopped game process: ${game.name}`);
      toast.info(`Stopped ${game.name}`);
    } catch (error) {
      const errorMessage = error instanceof Error ? error.message : String(error);
      addLog('error', `Failed to stop game process: ${errorMessage}`);
      toast.error('Failed to stop process', { description: errorMessage });
    } finally {
      gameToPlay.is_running = false;
      executableItem.is_running = false;
      setActiveGameName(null);
    }
  }
}

async function handleTestRPC(game: Game | null) {
  const state = isConnectedToRPC.value ? 'disconnect' : 'connect';

  if (!game && state === 'connect') {
    toast.warning('Select a game first to test RPC');
    return;
  }

  if (state === 'disconnect' || isConnecting.value) {
    await emit('event_disconnect');
    isConnectedToRPC.value = false;
    if (game) game.is_running = false;
    currentlyPlaying.value = null;
    setActiveGameName(null);
    isConnecting.value = false;
    toast.info('Disconnected from Discord RPC');
    return;
  }

  isRpcDialogOpen.value = true;
}

async function continueRPCRisk(game: Game | null) {
  if (!game) return;
  const gameToTest = gameList.value.find((g) => g.uid === game.uid);
  if (!gameToTest) return;

  isConnecting.value = true;
  isRpcDialogOpen.value = false;

  try {
    await invoke('connect_to_discord_rpc_3', {
      activity_json: JSON.stringify({
        app_id: gameToTest.id,
      }),
      action: 'connect',
    });
    isConnectedToRPC.value = true;
    gameToTest.is_running = true;
    currentlyPlaying.value = gameToTest.id;
    setActiveGameName(gameToTest.name);
    toast.success(`RPC connected for ${gameToTest.name}`);
  } catch (error) {
    const errorMessage = error instanceof Error ? error.message : String(error);
    toast.error('Failed to connect RPC', { description: errorMessage });
  } finally {
    isConnecting.value = false;
  }
}

provide<GameActionsProvider>(GameActionsKey, {
  canPlayGame,
  isGameInstalled,
  isExecutableRunning,
  isGameExecutableInstalled,
});
</script>

<template>
  <div class="mx-auto flex max-w-6xl flex-col gap-6 px-4 py-6 sm:px-6">
    <!-- Page Header -->
    <div class="flex flex-col gap-2 sm:flex-row sm:items-end sm:justify-between">
      <div class="flex flex-col gap-1">
        <h1 class="text-2xl font-semibold tracking-tight text-foreground">
          Game Handler
        </h1>
        <p class="text-sm text-muted-foreground">
          Search verified Discord games and launch lightweight runners to complete Quests.
        </p>
      </div>

      <div class="flex items-center gap-2">
        <Badge v-if="isRefreshing" variant="secondary" class="gap-1.5">
          <Spinner />
          Syncing catalog...
        </Badge>
        <Badge v-else-if="gameDB.length > 0" variant="outline">
          {{ gameDB.length.toLocaleString() }} games
        </Badge>

        <Button
          variant="outline"
          size="sm"
          :disabled="isRefreshing"
          @click="fetchGameList()"
        >
          <Spinner v-if="isRefreshing" data-icon="inline-start" />
          <RefreshCwIcon v-else data-icon="inline-start" />
          Refetch
        </Button>
      </div>
    </div>

    <!-- Search Bar -->
    <div ref="searchResultContainerRef" class="relative">
      <div class="relative flex items-center">
        <SearchIcon class="pointer-events-none absolute left-3 size-4 text-muted-foreground" />
        <Input
          v-model="searchQuery"
          type="text"
          placeholder="Search Discord verified games (e.g. Fortnite, Valorant, League of Legends)..."
          class="pl-9"
          @focus="openSearchResults"
        />
      </div>

      <!-- Search Dropdown -->
      <Card
        v-if="searchResultsIsOpen"
        class="absolute top-full right-0 left-0 z-40 mt-2 overflow-hidden shadow-lg"
      >
        <ScrollArea class="max-h-80">
          <div v-if="searchResults.length > 0" class="flex flex-col divide-y divide-border">
            <div
              v-for="result in searchResults"
              :key="result.item.id"
              class="flex items-center justify-between gap-3 px-4 py-3 transition-colors hover:bg-muted/50"
            >
              <div class="flex min-w-0 flex-1 flex-col gap-1">
                <div class="flex items-center gap-2">
                  <span class="truncate text-sm font-medium text-foreground">
                    {{ result.item.name }}
                  </span>
                  <Badge variant="secondary" class="shrink-0 text-[11px]">
                    {{ result.item.executables.length }} exe
                  </Badge>
                </div>
                <span class="font-mono text-xs text-muted-foreground">
                  ID: {{ result.item.id }}
                </span>
              </div>

              <Button
                size="sm"
                variant="secondary"
                class="shrink-0"
                @click="addGameToList(result.item)"
              >
                <PlusIcon data-icon="inline-start" />
                Add
              </Button>
            </div>
          </div>

          <div v-else class="p-6 text-center text-sm text-muted-foreground">
            <span v-if="searchQuery.trim().length > 0">
              No games matched "{{ searchQuery }}".
            </span>
            <span v-else>
              Start typing a game name to search the Discord catalog.
            </span>
          </div>
        </ScrollArea>
      </Card>
    </div>

    <!-- Main Two-Column Content -->
    <div class="grid grid-cols-1 items-start gap-6 lg:grid-cols-12">
      <!-- Left Column: Selected Games -->
      <Card class="lg:col-span-5">
        <CardHeader>
          <CardTitle>Selected Games</CardTitle>
          <CardDescription>
            Pick a game to manage its executables and activity.
          </CardDescription>
          <CardAction v-if="gameList.length > 0">
            <Badge variant="secondary">{{ gameList.length }}</Badge>
          </CardAction>
        </CardHeader>

        <CardContent>
          <Empty v-if="gameList.length === 0" class="py-8">
            <EmptyHeader>
              <EmptyMedia variant="icon">
                <Gamepad2Icon />
              </EmptyMedia>
              <EmptyTitle>No games added</EmptyTitle>
              <EmptyDescription>
                Search for a Discord verified game above and add it to your list.
              </EmptyDescription>
            </EmptyHeader>
          </Empty>

          <ScrollArea v-else class="max-h-[420px]">
            <div class="flex flex-col gap-2 pr-2">
              <div
                v-for="game in gameList"
                :key="game.uid"
                role="button"
                tabindex="0"
                :class="cn(
                  'flex cursor-pointer items-center justify-between gap-2 rounded-lg border border-border p-3 text-left transition-colors hover:bg-muted/50',
                  selectedGame?.uid === game.uid && 'border-primary bg-accent/60',
                )"
                @click="selectGame(game)"
                @keydown.enter="selectGame(game)"
              >
                <div class="flex min-w-0 flex-1 flex-col gap-1">
                  <div class="flex items-center gap-1.5">
                    <span class="truncate text-sm font-medium text-foreground">
                      {{ game.name }}
                    </span>
                    <CheckCircle2Icon class="size-3.5 shrink-0 text-primary" />
                  </div>

                  <div class="flex items-center gap-2">
                    <span class="truncate font-mono text-xs text-muted-foreground">
                      {{ game.id }}
                    </span>
                    <Badge v-if="game.is_running" variant="default" class="text-[10px]">
                      Running
                    </Badge>
                  </div>
                </div>

                <Button
                  v-if="!game.is_running"
                  variant="ghost"
                  size="icon-xs"
                  aria-label="Remove game"
                  @click.stop="removeGameFromList(game)"
                >
                  <Trash2Icon />
                </Button>
              </div>
            </div>
          </ScrollArea>
        </CardContent>
      </Card>

      <!-- Right Column: Game Actions & Status -->
      <div class="flex flex-col gap-6 lg:col-span-7">
        <Card>
          <CardHeader>
            <CardTitle>
              {{ selectedGame ? selectedGame.name : 'Game Actions' }}
            </CardTitle>
            <CardDescription v-if="selectedGame" class="font-mono text-xs">
              App ID: {{ selectedGame.id }}
            </CardDescription>
            <CardDescription v-else>
              Select a game from the left panel to launch or test RPC.
            </CardDescription>
            <CardAction v-if="selectedGame">
              <Button
                :variant="isConnecting || isConnectedToRPC ? 'destructive' : 'outline'"
                size="sm"
                @click="handleTestRPC(selectedGame)"
              >
                <RadioIcon data-icon="inline-start" />
                {{ isConnecting || isConnectedToRPC ? 'Disconnect RPC' : 'Test RPC' }}
              </Button>
            </CardAction>
          </CardHeader>

          <CardContent class="flex flex-col gap-4">
            <Empty v-if="!selectedGame" class="py-8">
              <EmptyHeader>
                <EmptyMedia variant="icon">
                  <MousePointerClickIcon />
                </EmptyMedia>
                <EmptyTitle>No game selected</EmptyTitle>
                <EmptyDescription>
                  Choose a game from your list to see its launchable executables.
                </EmptyDescription>
              </EmptyHeader>
            </Empty>

            <template v-else>
              <div
                v-if="selectedGame.aliases && selectedGame.aliases.length > 0"
                class="flex flex-wrap items-center gap-1.5"
              >
                <span class="text-xs text-muted-foreground">Aliases:</span>
                <Badge
                  v-for="alias in selectedGame.aliases"
                  :key="alias"
                  variant="outline"
                  class="font-mono text-[11px]"
                >
                  {{ alias }}
                </Badge>
              </div>

              <Separator />

              <GameExecutables
                :game="selectedGame"
                @play="playGame"
                @stop="stopPlaying"
                @install_and_play="installAndPlay"
              />
            </template>
          </CardContent>
        </Card>

        <!-- Active Status Card -->
        <Card>
          <CardHeader>
            <CardTitle class="flex items-center gap-2 text-base">
              <ActivityIcon class="size-4 text-muted-foreground" />
              Session Status
            </CardTitle>
            <CardDescription>
              Check Discord to verify that your game or Quest progress is active.
            </CardDescription>
          </CardHeader>
          <CardContent>
            <div
              v-if="currentlyPlayingGame"
              class="flex items-center justify-between gap-3 rounded-lg border border-border bg-muted/40 px-3 py-2.5"
            >
              <div class="flex min-w-0 items-center gap-2.5">
                <span class="size-2 shrink-0 rounded-full bg-primary" />
                <span class="truncate text-sm font-medium text-foreground">
                  {{ currentlyPlayingGame.name }}
                </span>
              </div>
              <Badge variant="default">Active</Badge>
            </div>
            <p v-else class="text-sm text-muted-foreground">
              Not playing any game right now.
            </p>
          </CardContent>
        </Card>
      </div>
    </div>

    <!-- RPC Confirmation Dialog -->
    <AlertDialog v-model:open="isRpcDialogOpen">
      <AlertDialogContent>
        <AlertDialogHeader>
          <AlertDialogTitle>Connect via Discord RPC?</AlertDialogTitle>
          <AlertDialogDescription>
            This experimental feature sends a Rich Presence activity directly using the game's App ID without running a process. Discord Quests do not count plain RPC, and using third-party App IDs may violate Discord's Terms of Service.
          </AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter>
          <AlertDialogCancel>Cancel</AlertDialogCancel>
          <AlertDialogAction @click="continueRPCRisk(selectedGame)">
            Accept risk &amp; continue
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  </div>
</template>
