<script setup lang="ts">
import { computed, ref } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { emit } from '@tauri-apps/api/event';
import { toast } from 'vue-sonner';
import { RadioIcon, ScrollTextIcon, Trash2Icon } from '@lucide/vue';
import { useGlobalState, type AppLogObject } from '@/composables/app-state';
import { DEFAULT_APP_ID } from '@/composables/custom-activity';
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
import { ScrollArea } from '@/components/ui/scroll-area';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';

const ActivityKind = {
  Playing: 0,
  Listening: 2,
  Watching: 3,
  Competing: 5,
} as const;

const isConnected = ref(false);
const logFilter = ref<'all' | AppLogObject['type']>('all');
const { logs, clearLogs } = useGlobalState();

const filteredLogs = computed(() => {
  if (logFilter.value === 'all') return logs.value;
  return logs.value.filter((log) => log.type === logFilter.value);
});

function handleLogFilterChange(value: unknown) {
  if (value === 'all' || value === 'info' || value === 'error' || value === 'warning' || value === 'debug') {
    logFilter.value = value;
  }
}

function logBadgeVariant(type: AppLogObject['type']) {
  switch (type) {
    case 'error':
      return 'destructive' as const;
    case 'warning':
      return 'outline' as const;
    default:
      return 'secondary' as const;
  }
}

async function discordTest() {
  const appIdCode = DEFAULT_APP_ID;

  if (isConnected.value) {
    await emit('event_disconnect');
    isConnected.value = false;
    toast.info('Disconnected test RPC');
    return;
  }

  try {
    await invoke('connect_to_discord_rpc_3', {
      activity_json: JSON.stringify({
        app_id: appIdCode,
        details: 'Testing Discord RPC Connection',
        state: 'Quest Completer Sandbox',
        activity_kind: ActivityKind.Playing,
        timestamp: createAgoTimestamp('0h 15m'),
      }),
      action: 'connect',
    });
    isConnected.value = true;
    toast.success('Connected test RPC');
  } catch (error) {
    const errorMessage = error instanceof Error ? error.message : String(error);
    toast.error('Failed to connect test RPC', { description: errorMessage });
  }
}

function createAgoTimestamp(input: string) {
  const time = input.split(' ');
  let hours = 0;
  let minutes = 0;

  for (let i = 0; i < time.length; i++) {
    if (time[i].includes('h')) {
      hours = parseInt(time[i]);
    } else if (time[i].includes('m')) {
      minutes = parseInt(time[i]);
    }
  }

  const date = new Date();
  date.setHours(date.getHours() - hours);
  date.setMinutes(date.getMinutes() - minutes);

  return Math.floor(date.getTime() / 1000);
}
</script>

<template>
  <div class="mx-auto flex max-w-6xl flex-col gap-6 px-4 py-6 sm:px-6">
    <div class="flex flex-col gap-1">
      <h1 class="text-2xl font-semibold tracking-tight text-foreground">
        Playground &amp; Logs
      </h1>
      <p class="text-sm text-muted-foreground">
        Test Discord RPC connectivity and inspect live application logs.
      </p>
    </div>

    <Card>
      <CardHeader>
        <CardTitle>Discord RPC Sandbox</CardTitle>
        <CardDescription>
          Send a sample Rich Presence payload to verify your Discord IPC connection.
        </CardDescription>
        <CardAction>
          <Badge :variant="isConnected ? 'default' : 'secondary'">
            {{ isConnected ? 'Connected' : 'Disconnected' }}
          </Badge>
        </CardAction>
      </CardHeader>
      <CardContent>
        <Button
          :variant="isConnected ? 'destructive' : 'default'"
          @click="discordTest"
        >
          <RadioIcon data-icon="inline-start" />
          {{ isConnected ? 'Disconnect Test RPC' : 'Connect Test RPC' }}
        </Button>
      </CardContent>
    </Card>

    <Card>
      <CardHeader>
        <CardTitle>Application Logs</CardTitle>
        <CardDescription>
          Runtime events from game catalog syncing, process launches, and RPC.
        </CardDescription>
        <CardAction>
          <Button
            variant="outline"
            size="sm"
            :disabled="logs.length === 0"
            @click="clearLogs"
          >
            <Trash2Icon data-icon="inline-start" />
            Clear Logs
          </Button>
        </CardAction>
      </CardHeader>

      <CardContent class="flex flex-col gap-3">
        <div v-if="logs.length > 0" class="flex flex-wrap items-center justify-between gap-2">
          <ToggleGroup
            type="single"
            variant="outline"
            size="sm"
            :model-value="logFilter"
            @update:model-value="handleLogFilterChange"
          >
            <ToggleGroupItem value="all">All</ToggleGroupItem>
            <ToggleGroupItem value="info">Info</ToggleGroupItem>
            <ToggleGroupItem value="warning">Warn</ToggleGroupItem>
            <ToggleGroupItem value="error">Error</ToggleGroupItem>
          </ToggleGroup>
          <span class="text-xs text-muted-foreground">
            {{ filteredLogs.length }} / {{ logs.length }} entries
          </span>
        </div>

        <Empty v-if="filteredLogs.length === 0" class="py-8">
          <EmptyHeader>
            <EmptyMedia variant="icon">
              <ScrollTextIcon />
            </EmptyMedia>
            <EmptyTitle>{{ logs.length === 0 ? 'No logs yet' : 'No matching logs' }}</EmptyTitle>
            <EmptyDescription>
              {{ logs.length === 0 ? 'Activity logs will appear here as you search and run games.' : 'Try selecting another log level filter.' }}
            </EmptyDescription>
          </EmptyHeader>
        </Empty>

        <ScrollArea v-else class="h-72 rounded-lg border border-border bg-muted/30 p-3">
          <div class="flex flex-col gap-2">
            <div
              v-for="(log, index) in filteredLogs"
              :key="index"
              class="flex flex-wrap items-center gap-2 font-mono text-xs"
            >
              <span class="shrink-0 text-muted-foreground">
                {{ new Date(log.timestamp).toLocaleTimeString() }}
              </span>
              <Badge :variant="logBadgeVariant(log.type)" class="shrink-0 text-[10px] uppercase">
                {{ log.type }}
              </Badge>
              <span class="break-all text-foreground">
                {{ log.message }}
              </span>
            </div>
          </div>
        </ScrollArea>
      </CardContent>
    </Card>
  </div>
</template>
