<script setup lang="ts">
import { computed, onBeforeUnmount, ref, watch } from 'vue';
import {
  ClockIcon,
  ExternalLinkIcon,
  Gamepad2Icon,
  HeadphonesIcon,
  ImageIcon,
  RadioIcon,
  TrophyIcon,
  TvIcon,
  UsersIcon,
} from '@lucide/vue';
import { Pages, useGlobalState } from '@/composables/app-state';
import {
  ActivityKind,
  getActivityKindPrefix,
  type CustomActivityConfig,
  type CustomActivityRpcStatus,
} from '@/composables/custom-activity';
import { Badge } from '@/components/ui/badge';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Separator } from '@/components/ui/separator';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';

const props = defineProps<{
  config: CustomActivityConfig;
  rpcStatus: CustomActivityRpcStatus;
}>();

const { page } = useGlobalState();
const tick = ref(0);
const largeImgBroken = ref(false);
const smallImgBroken = ref(false);
let timerId: ReturnType<typeof setInterval> | null = null;

function stopTimer() {
  if (timerId !== null) {
    clearInterval(timerId);
    timerId = null;
  }
}

watch(
  [() => page.value === Pages.ACTIVITY, () => props.config.timestampMode !== 'none'],
  ([isVisible, needsTimer]) => {
    if (isVisible && needsTimer) {
      if (timerId === null) {
        timerId = setInterval(() => {
          tick.value += 1;
        }, 1000);
      }
    } else {
      stopTimer();
    }
  },
  { immediate: true },
);

onBeforeUnmount(() => {
  stopTimer();
});

watch(
  () => props.config.largeImageKey,
  () => {
    largeImgBroken.value = false;
  },
);

watch(
  () => props.config.smallImageKey,
  () => {
    smallImgBroken.value = false;
  },
);

function isHttpUrl(value: string): boolean {
  return /^https?:\/\//i.test(value.trim());
}

const largeImageIsUrl = computed(
  () => isHttpUrl(props.config.largeImageKey) && !largeImgBroken.value,
);
const smallImageIsUrl = computed(
  () => isHttpUrl(props.config.smallImageKey) && !smallImgBroken.value,
);

const kindPrefix = computed(() => getActivityKindPrefix(props.config.activityKind));

const kindIcon = computed(() => {
  switch (props.config.activityKind) {
    case ActivityKind.Listening:
      return HeadphonesIcon;
    case ActivityKind.Watching:
      return TvIcon;
    case ActivityKind.Competing:
      return TrophyIcon;
    default:
      return Gamepad2Icon;
  }
});

function formatDuration(totalSeconds: number): string {
  const safe = Math.max(0, Math.floor(totalSeconds));
  const hours = Math.floor(safe / 3600);
  const minutes = Math.floor((safe % 3600) / 60);
  const seconds = safe % 60;
  const pad = (n: number) => String(n).padStart(2, '0');
  if (hours > 0) {
    return `${pad(hours)}:${pad(minutes)}:${pad(seconds)}`;
  }
  return `${pad(minutes)}:${pad(seconds)}`;
}

const timerLabel = computed(() => {
  const elapsedTick = tick.value;
  switch (props.config.timestampMode) {
    case 'elapsed_now':
      return `${formatDuration(elapsedTick)} elapsed`;
    case 'elapsed_offset': {
      const base =
        Math.max(0, Number(props.config.elapsedHours) || 0) * 3600 +
        Math.max(0, Number(props.config.elapsedMinutes) || 0) * 60;
      return `${formatDuration(base + elapsedTick)} elapsed`;
    }
    case 'countdown': {
      const total = Math.max(1, Number(props.config.countdownMinutes) || 1) * 60;
      const remaining = Math.max(0, total - (elapsedTick % (total + 1)));
      return `${formatDuration(remaining)} left`;
    }
    default:
      return null;
  }
});

const stateLine = computed(() => {
  const baseState = props.config.state.trim();
  if (props.config.partyEnabled) {
    const cur = Math.max(1, Number(props.config.partySize) || 1);
    const max = Math.max(cur, Number(props.config.partyMax) || cur);
    const partyText = `(${cur} of ${max})`;
    return baseState ? `${baseState} ${partyText}` : `In a Party ${partyText}`;
  }
  return baseState;
});

const visibleButtons = computed(() =>
  props.config.buttons
    .filter((b) => b.label.trim().length > 0)
    .slice(0, 2),
);
</script>

<template>
  <Card class="overflow-hidden">
    <CardHeader class="pb-3">
      <div class="flex items-center justify-between gap-2">
        <CardTitle class="text-sm font-semibold">Live Discord Preview</CardTitle>
        <Badge :variant="rpcStatus.connected ? 'default' : 'secondary'" class="gap-1.5 text-[11px]">
          <span
            class="size-1.5 rounded-full"
            :class="rpcStatus.connected ? 'bg-primary-foreground animate-pulse' : 'bg-muted-foreground'"
          />
          {{ rpcStatus.connected ? 'Live on Discord' : 'Preview' }}
        </Badge>
      </div>
    </CardHeader>

    <CardContent class="flex flex-col gap-4">
      <!-- Simulated Discord Profile Activity Card -->
      <div class="rounded-xl border border-border bg-muted/40 p-4">
        <div class="mb-3 flex items-center justify-between gap-2">
          <div class="flex items-center gap-1.5 text-[11px] font-semibold tracking-wider text-muted-foreground uppercase">
            <component :is="kindIcon" class="size-3.5" />
            <span>{{ kindPrefix }}</span>
          </div>
          <span
            v-if="config.partyEnabled"
            class="inline-flex items-center gap-1 text-[11px] text-muted-foreground"
          >
            <UsersIcon class="size-3" />
            {{ config.partyPrivacy === 1 ? 'Public' : 'Private' }}
          </span>
        </div>

        <div class="flex items-start gap-3.5">
          <!-- Large + Small Asset Area -->
          <div class="relative shrink-0">
            <Tooltip>
              <TooltipTrigger as-child>
                <div
                  class="flex size-16 items-center justify-center overflow-hidden rounded-xl border border-border bg-card shadow-xs sm:size-20"
                >
                  <img
                    v-if="largeImageIsUrl"
                    :src="config.largeImageKey.trim()"
                    :alt="config.largeImageText || 'Large activity asset'"
                    class="size-full object-cover"
                    @error="largeImgBroken = true"
                  />
                  <div
                    v-else-if="config.largeImageKey.trim()"
                    class="flex flex-col items-center justify-center gap-1 px-1.5 text-center"
                  >
                    <ImageIcon class="size-5 text-muted-foreground" />
                    <span class="line-clamp-1 max-w-14 font-mono text-[9px] text-muted-foreground">
                      {{ config.largeImageKey.trim() }}
                    </span>
                  </div>
                  <component
                    :is="kindIcon"
                    v-else
                    class="size-7 text-muted-foreground"
                  />
                </div>
              </TooltipTrigger>
              <TooltipContent v-if="config.largeImageText.trim()">
                {{ config.largeImageText.trim() }}
              </TooltipContent>
            </Tooltip>

            <!-- Small Image Badge -->
            <Tooltip v-if="config.smallImageKey.trim()">
              <TooltipTrigger as-child>
                <div
                  class="absolute -right-1.5 -bottom-1.5 flex size-6 items-center justify-center overflow-hidden rounded-full border-2 border-card bg-secondary shadow-xs"
                >
                  <img
                    v-if="smallImageIsUrl"
                    :src="config.smallImageKey.trim()"
                    :alt="config.smallImageText || 'Small activity asset'"
                    class="size-full object-cover"
                    @error="smallImgBroken = true"
                  />
                  <RadioIcon v-else class="size-3 text-secondary-foreground" />
                </div>
              </TooltipTrigger>
              <TooltipContent v-if="config.smallImageText.trim()">
                {{ config.smallImageText.trim() }}
              </TooltipContent>
            </Tooltip>
          </div>

          <!-- Text Metadata -->
          <div class="flex min-w-0 flex-1 flex-col gap-0.5">
            <p class="truncate text-sm font-semibold text-foreground">
              {{ config.displayName.trim() || 'Custom Activity' }}
            </p>
            <p
              v-if="config.details.trim()"
              class="truncate text-xs text-foreground/90"
            >
              {{ config.details.trim() }}
            </p>
            <p
              v-if="stateLine"
              class="truncate text-xs text-muted-foreground"
            >
              {{ stateLine }}
            </p>
            <p
              v-if="timerLabel"
              class="mt-0.5 inline-flex items-center gap-1 font-mono text-[11px] text-muted-foreground"
            >
              <ClockIcon class="size-3 shrink-0" />
              <span>{{ timerLabel }}</span>
            </p>
          </div>
        </div>

        <!-- Preview Action Buttons -->
        <div v-if="visibleButtons.length > 0" class="mt-3.5 flex flex-col gap-2">
          <div
            v-for="(btn, idx) in visibleButtons"
            :key="idx"
            class="flex h-8 w-full items-center justify-center gap-1.5 rounded-md border border-border bg-secondary/80 px-3 text-xs font-medium text-secondary-foreground"
          >
            <span class="truncate">{{ btn.label.trim() }}</span>
            <ExternalLinkIcon class="size-3 shrink-0 opacity-60" />
          </div>
        </div>
      </div>

      <Separator />

      <!-- Session Details -->
      <div class="flex flex-col gap-1.5 text-xs text-muted-foreground">
        <div class="flex items-center justify-between gap-2">
          <span>Application ID</span>
          <span class="font-mono text-foreground">{{ config.appId.trim() || 'Not set' }}</span>
        </div>
        <div v-if="rpcStatus.connected && rpcStatus.username" class="flex items-center justify-between gap-2">
          <span>Connected Account</span>
          <span class="font-medium text-foreground">{{ rpcStatus.username }}</span>
        </div>
      </div>
    </CardContent>
  </Card>
</template>
