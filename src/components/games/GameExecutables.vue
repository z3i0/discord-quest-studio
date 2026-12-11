<script setup lang="ts">
import { computed, inject } from 'vue';
import { path } from '@tauri-apps/api';
import { AlertTriangleIcon, InfoIcon, PlayIcon, SquareIcon } from '@lucide/vue';
import { GameActionsKey, getCurrentOS, getPlatformLabel, isMacOS } from '@/constants/constants';
import { type Game, type GameActionsProvider, type GameExecutable } from '@/types/types';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';

const props = defineProps<{
  game: Game;
}>();

const emit = defineEmits<{
  play: [{ game: Game; executable: GameExecutable }];
  stop: [{ game: Game; executable: GameExecutable }];
  install_and_play: [{ game: Game; executable: GameExecutable }];
}>();

const gameActions = inject<GameActionsProvider>(GameActionsKey);

function isValidPath(name: string) {
  const illegalChars = ['>', '<', ':', '"', '|', '?', '*'];
  return !illegalChars.some((char) => name.includes(char));
}

const validExecutables = computed(() =>
  props.game.executables.filter((executable) => isValidPath(executable.name)),
);

const currentPlatform = getCurrentOS();
const currentPlatformLabel = getPlatformLabel(currentPlatform);
const isMac = isMacOS();

const filteredExecutables = computed(() => {
  const platformMatches = validExecutables.value.filter(
    (executable) => executable.os === currentPlatform,
  );

  if (platformMatches.length > 0) {
    return platformMatches;
  }

  return validExecutables.value;
});

const usingCrossPlatformFallback = computed(() => {
  if (validExecutables.value.length === 0) {
    return false;
  }

  return !validExecutables.value.some((executable) => executable.os === currentPlatform);
});

function splitExecutableName(executable: GameExecutable) {
  const allSections = executable.name.split(/\\|\//);
  const last = allSections[allSections.length - 1];
  const name = last?.split('.').slice(0, -1).join('.') || last;
  return [...allSections.slice(0, -1), name];
}

function getExecutablePath(executable: GameExecutable) {
  const allSections = executable.name.split(/\\|\//);
  return [...allSections.slice(0, -1)].join(path.sep());
}

function getFilename(executable: GameExecutable) {
  return executable.name.split(/\\|\//).pop();
}

function handleLaunch(executable: GameExecutable) {
  const payload = {
    game: props.game,
    executable: {
      path: getExecutablePath(executable),
      segments: splitExecutableName(executable).length,
      filename: getFilename(executable),
      ...executable,
    },
  };

  if (executable.is_running) {
    emit('stop', payload);
  } else if (!gameActions?.isGameExecutableInstalled(executable)) {
    emit('install_and_play', payload);
  } else {
    emit('play', payload);
  }
}
</script>

<template>
  <div class="flex flex-col gap-3">
    <Alert v-if="isMac">
      <InfoIcon />
      <AlertTitle>macOS Window Notice</AlertTitle>
      <AlertDescription>
        A small game window opens while playing. Discord on macOS usually only detects apps with a visible window.
      </AlertDescription>
    </Alert>

    <Alert v-if="usingCrossPlatformFallback">
      <InfoIcon />
      <AlertTitle>Cross-platform fallback</AlertTitle>
      <AlertDescription>
        No {{ currentPlatformLabel }} executable is registered for this game. Using executables from other platforms as a fallback.
      </AlertDescription>
    </Alert>

    <Alert v-if="filteredExecutables.length === 0" variant="destructive">
      <AlertTriangleIcon />
      <AlertTitle>No launchable executables</AlertTitle>
      <AlertDescription>
        Discord has not registered any desktop executables for this game yet.
      </AlertDescription>
    </Alert>

    <div v-if="filteredExecutables.length > 0" class="flex flex-col gap-2">
      <h3 class="text-sm font-medium text-foreground">
        Executables
      </h3>

      <div class="flex flex-col gap-2">
        <div
          v-for="executable in filteredExecutables"
          :key="executable.name"
          class="flex flex-col items-stretch gap-2.5 rounded-lg border border-border bg-muted/30 p-2.5 sm:flex-row sm:items-center sm:justify-between"
        >
          <div class="flex min-w-0 flex-1 items-center gap-2">
            <Badge variant="outline" class="shrink-0 font-mono text-[11px]">
              {{ executable.os }}
            </Badge>

            <div class="flex min-w-0 flex-1 items-center gap-1 overflow-x-auto">
              <Badge
                v-for="(section, i) in splitExecutableName(executable)"
                :key="i"
                variant="secondary"
                class="shrink-0 font-mono text-[11px]"
              >
                {{ section }}
              </Badge>
            </div>
          </div>

          <Button
            :variant="gameActions?.isExecutableRunning(executable) ? 'destructive' : 'default'"
            size="sm"
            class="shrink-0"
            @click="handleLaunch(executable)"
          >
            <SquareIcon v-if="gameActions?.isExecutableRunning(executable)" data-icon="inline-start" />
            <PlayIcon v-else data-icon="inline-start" />
            {{ gameActions?.isExecutableRunning(executable) ? 'Stop' : 'Play' }}
          </Button>
        </div>
      </div>
    </div>
  </div>
</template>
