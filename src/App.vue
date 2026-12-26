<script setup lang="ts">
import { defineAsyncComponent, onBeforeUnmount, onMounted, reactive, watch } from 'vue';
import 'vue-sonner/style.css';
import MainLayout from '@/components/layout/MainLayout.vue';
import { Toaster } from '@/components/ui/sonner';
import { TooltipProvider } from '@/components/ui/tooltip';
import { Pages, useGlobalState } from '@/composables/app-state';
import { useAppUpdater } from '@/composables/app-updater';
import HomeView from '@/pages/HomeView.vue';
import MobileApp from '@/mobile/MobileApp.vue';

// The Android WebView user agent is a reliable runtime discriminator here;
// desktop builds continue to use the original layout and pages.
const isAndroidRuntime = /Android/i.test(navigator.userAgent);

const ActivityStudioView = defineAsyncComponent(() => import('@/pages/ActivityStudioView.vue'));
const Playground = defineAsyncComponent(() => import('@/pages/Playground.vue'));
const SettingsView = defineAsyncComponent(() => import('@/pages/SettingsView.vue'));

const { page, settings } = useGlobalState();
const { loadCurrentVersion, checkForUpdates } = useAppUpdater();

const visitedPages = reactive(new Set<Pages>([page.value]));

watch(
  page,
  (nextPage) => {
    visitedPages.add(nextPage);
  },
  { immediate: true },
);

let startupUpdateTimer: ReturnType<typeof setTimeout> | null = null;

onMounted(() => {
  if (isAndroidRuntime) return;
  startupUpdateTimer = setTimeout(() => {
    void loadCurrentVersion();
    if (settings.value.autoCheckUpdates) {
      void checkForUpdates({ silent: true });
    }
  }, 1500);
});

onBeforeUnmount(() => {
  if (startupUpdateTimer) {
    clearTimeout(startupUpdateTimer);
    startupUpdateTimer = null;
  }
});
</script>

<template>
  <MobileApp v-if="isAndroidRuntime" />
  <TooltipProvider v-else>
    <MainLayout>
      <HomeView v-show="page === Pages.HOME" />
      <ActivityStudioView
        v-if="visitedPages.has(Pages.ACTIVITY)"
        v-show="page === Pages.ACTIVITY"
      />
      <Playground
        v-if="visitedPages.has(Pages.PLAYGROUND)"
        v-show="page === Pages.PLAYGROUND"
      />
      <SettingsView
        v-if="visitedPages.has(Pages.SETTINGS)"
        v-show="page === Pages.SETTINGS"
      />
    </MainLayout>
    <Toaster position="bottom-right" />
  </TooltipProvider>
</template>
