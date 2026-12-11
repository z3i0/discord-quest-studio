<script setup lang="ts">
import { onMounted } from 'vue';
import 'vue-sonner/style.css';
import MainLayout from '@/components/layout/MainLayout.vue';
import { Toaster } from '@/components/ui/sonner';
import { TooltipProvider } from '@/components/ui/tooltip';
import { Pages, useGlobalState } from '@/composables/app-state';
import { useAppUpdater } from '@/composables/app-updater';
import ActivityStudioView from '@/pages/ActivityStudioView.vue';
import HomeView from '@/pages/HomeView.vue';
import Playground from '@/pages/Playground.vue';
import SettingsView from '@/pages/SettingsView.vue';

const { page, settings } = useGlobalState();
const { loadCurrentVersion, checkForUpdates } = useAppUpdater();

onMounted(() => {
  void loadCurrentVersion();
  if (settings.value.autoCheckUpdates) {
    void checkForUpdates({ silent: true });
  }
});
</script>

<template>
  <TooltipProvider>
    <MainLayout>
      <HomeView v-show="page === Pages.HOME" />
      <ActivityStudioView v-show="page === Pages.ACTIVITY" />
      <Playground v-show="page === Pages.PLAYGROUND" />
      <SettingsView v-show="page === Pages.SETTINGS" />
    </MainLayout>
    <Toaster position="bottom-right" />
  </TooltipProvider>
</template>
