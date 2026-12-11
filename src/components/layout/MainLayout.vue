<script setup lang="ts">
import { computed, ref } from 'vue';
import { useColorMode } from '@vueuse/core';
import {
  Gamepad2Icon,
  MenuIcon,
  MoonIcon,
  SettingsIcon,
  SparklesIcon,
  SunIcon,
  TerminalIcon,
} from '@lucide/vue';
import { Pages, useGlobalState } from '@/composables/app-state';
import { useAppUpdater } from '@/composables/app-updater';
import { useCustomActivityStore } from '@/composables/custom-activity';
import { getCurrentOS, getPlatformLabel } from '@/constants/constants';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Separator } from '@/components/ui/separator';
import {
  Sheet,
  SheetContent,
  SheetDescription,
  SheetHeader,
  SheetTitle,
  SheetTrigger,
} from '@/components/ui/sheet';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import IconRustLang from '@/components/icons/IconRustLang.vue';
import IconVueJs from '@/components/icons/IconVueJs.vue';

const { page, setPage, activeGameName, logs } = useGlobalState();
const { hasUpdate, availableVersion } = useAppUpdater();
const { rpcStatus, activeTemplateName } = useCustomActivityStore();

const mode = useColorMode({
  initialValue: 'dark',
});

const isDark = computed(() => {
  if (mode.value === 'auto') {
    return window.matchMedia?.('(prefers-color-scheme: dark)').matches ?? true;
  }
  return mode.value === 'dark';
});

function toggleTheme() {
  mode.value = isDark.value ? 'light' : 'dark';
}

const mobileMenuOpen = ref(false);
const platformLabel = getPlatformLabel(getCurrentOS());

interface NavItem {
  id: Pages;
  label: string;
  icon: typeof Gamepad2Icon;
  badge?: () => string | null;
}

interface NavGroup {
  label: string;
  items: NavItem[];
}

const navGroups: NavGroup[] = [
  {
    label: 'Workspace',
    items: [
      {
        id: Pages.HOME,
        label: 'Games',
        icon: Gamepad2Icon,
      },
      {
        id: Pages.ACTIVITY,
        label: 'Custom Activity',
        icon: SparklesIcon,
        badge: () => (rpcStatus.value.connected ? 'Live' : null),
      },
    ],
  },
  {
    label: 'Tools',
    items: [
      {
        id: Pages.PLAYGROUND,
        label: 'RPC & Logs',
        icon: TerminalIcon,
        badge: () => (logs.value.length > 0 ? String(logs.value.length) : null),
      },
    ],
  },
  {
    label: 'System',
    items: [
      {
        id: Pages.SETTINGS,
        label: 'Settings',
        icon: SettingsIcon,
        badge: () => (hasUpdate.value ? `v${availableVersion.value}` : null),
      },
    ],
  },
];

const currentPageTitle = computed(() => {
  switch (page.value) {
    case Pages.HOME:
      return 'Games';
    case Pages.ACTIVITY:
      return 'Custom Activity';
    case Pages.PLAYGROUND:
      return 'RPC & Logs';
    case Pages.SETTINGS:
      return 'Settings';
    default:
      return 'Discord Quest Studio';
  }
});

function navigateTo(target: Pages) {
  setPage(target);
  mobileMenuOpen.value = false;
}
</script>

<template>
  <div class="flex h-dvh w-full overflow-hidden bg-background text-foreground">
    <!-- Desktop Sidebar -->
    <aside class="hidden w-60 shrink-0 flex-col border-r border-border bg-sidebar text-sidebar-foreground md:flex">
      <!-- Brand -->
      <div class="flex h-14 shrink-0 items-center gap-2.5 px-4">
        <img
          src="/logo.png"
          alt="Discord Quest Studio"
          class="size-8 shrink-0 rounded-lg object-cover ring-1 ring-border"
        />
        <div class="flex min-w-0 flex-col">
          <span class="truncate text-sm font-semibold tracking-tight">
            Quest Studio
          </span>
          <span class="truncate text-[11px] text-muted-foreground">
            Discord Activity Tool
          </span>
        </div>
      </div>

      <Separator />

      <!-- Organized Navigation Groups -->
      <nav class="flex flex-1 flex-col gap-5 overflow-y-auto p-3" aria-label="Main navigation">
        <div v-for="group in navGroups" :key="group.label" class="flex flex-col gap-1">
          <span class="px-2 pb-1 text-[11px] font-medium tracking-wider text-muted-foreground uppercase">
            {{ group.label }}
          </span>
          <Button
            v-for="item in group.items"
            :key="item.id"
            :variant="page === item.id ? 'secondary' : 'ghost'"
            class="w-full justify-between"
            @click="navigateTo(item.id)"
          >
            <span class="flex items-center gap-2 truncate">
              <component :is="item.icon" data-icon="inline-start" />
              <span class="truncate">{{ item.label }}</span>
            </span>
            <Badge
              v-if="item.badge && item.badge()"
              variant="outline"
              class="ml-auto text-[10px]"
            >
              {{ item.badge() }}
            </Badge>
          </Button>
        </div>
      </nav>

      <!-- Sidebar Footer -->
      <div class="mt-auto flex flex-col gap-2 p-3">
        <div
          v-if="activeGameName"
          class="flex items-center gap-2 rounded-lg border border-border bg-card px-2.5 py-2"
        >
          <span class="size-2 shrink-0 rounded-full bg-primary" />
          <span class="truncate text-xs font-medium text-foreground">
            {{ activeGameName }}
          </span>
        </div>

        <div
          v-if="rpcStatus.connected"
          class="flex items-center gap-2 rounded-lg border border-border bg-card px-2.5 py-2"
        >
          <span class="size-2 shrink-0 animate-pulse rounded-full bg-primary" />
          <span class="truncate text-xs font-medium text-foreground">
            RPC: {{ activeTemplateName || 'Active' }}
          </span>
        </div>

        <Separator />

        <div class="flex items-center justify-between gap-2 px-1 pt-1 text-xs text-muted-foreground">
          <span class="flex items-center gap-1.5">
            <IconRustLang class="size-3.5 text-foreground" />
            <IconVueJs class="size-3.5" />
            <span>Tauri v2</span>
          </span>
          <Badge variant="outline" class="text-[10px]">
            {{ platformLabel }}
          </Badge>
        </div>
      </div>
    </aside>

    <!-- Main Content Column -->
    <div class="flex min-w-0 flex-1 flex-col overflow-hidden">
      <!-- Top Header Bar -->
      <header class="shrink-0 bg-card/80 backdrop-blur-sm">
        <div class="flex h-14 items-center justify-between gap-3 px-4 sm:px-6">
          <div class="flex min-w-0 items-center gap-2.5">
            <!-- Mobile Sheet Menu -->
            <Sheet v-model:open="mobileMenuOpen">
              <SheetTrigger as-child>
                <Button
                  variant="ghost"
                  size="icon-sm"
                  class="md:hidden"
                  aria-label="Open navigation menu"
                >
                  <MenuIcon />
                </Button>
              </SheetTrigger>
              <SheetContent side="left" class="flex w-64 flex-col p-0">
                <SheetHeader class="border-b border-border px-4 py-3.5 text-left">
                  <SheetTitle class="flex items-center gap-2 text-sm">
                    <img
                      src="/logo.png"
                      alt="Discord Quest Studio"
                      class="size-6 shrink-0 rounded-md object-cover ring-1 ring-border"
                    />
                    Quest Studio
                  </SheetTitle>
                  <SheetDescription class="sr-only">
                    Application navigation menu
                  </SheetDescription>
                </SheetHeader>

                <nav class="flex flex-1 flex-col gap-5 overflow-y-auto p-3" aria-label="Mobile navigation">
                  <div v-for="group in navGroups" :key="group.label" class="flex flex-col gap-1">
                    <span class="px-2 pb-1 text-[11px] font-medium tracking-wider text-muted-foreground uppercase">
                      {{ group.label }}
                    </span>
                    <Button
                      v-for="item in group.items"
                      :key="item.id"
                      :variant="page === item.id ? 'secondary' : 'ghost'"
                      class="w-full justify-between"
                      @click="navigateTo(item.id)"
                    >
                      <span class="flex items-center gap-2 truncate">
                        <component :is="item.icon" data-icon="inline-start" />
                        <span class="truncate">{{ item.label }}</span>
                      </span>
                      <Badge
                        v-if="item.badge && item.badge()"
                        variant="outline"
                        class="ml-auto text-[10px]"
                      >
                        {{ item.badge() }}
                      </Badge>
                    </Button>
                  </div>
                </nav>

                <div class="border-t border-border p-3">
                  <div class="flex items-center justify-between text-xs text-muted-foreground">
                    <span>Platform</span>
                    <Badge variant="outline">{{ platformLabel }}</Badge>
                  </div>
                </div>
              </SheetContent>
            </Sheet>

            <span class="truncate text-sm font-semibold tracking-tight sm:text-base">
              {{ currentPageTitle }}
            </span>
          </div>

          <div class="flex shrink-0 items-center gap-2">
            <Badge
              v-if="activeGameName"
              variant="secondary"
              class="hidden max-w-44 gap-1.5 sm:inline-flex md:hidden"
            >
              <span class="size-1.5 shrink-0 rounded-full bg-primary" />
              <span class="truncate">{{ activeGameName }}</span>
            </Badge>

            <Tooltip>
              <TooltipTrigger as-child>
                <Button
                  variant="ghost"
                  size="icon-sm"
                  :aria-label="isDark ? 'Switch to light theme' : 'Switch to dark theme'"
                  @click="toggleTheme"
                >
                  <SunIcon v-if="isDark" />
                  <MoonIcon v-else />
                </Button>
              </TooltipTrigger>
              <TooltipContent>
                {{ isDark ? 'Light mode' : 'Dark mode' }}
              </TooltipContent>
            </Tooltip>
          </div>
        </div>
        <Separator />
      </header>

      <!-- Scrollable Page Body -->
      <main class="flex-1 overflow-y-auto">
        <slot />
      </main>
    </div>
  </div>
</template>
