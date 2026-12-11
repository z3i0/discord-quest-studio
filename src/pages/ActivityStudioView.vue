<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, shallowRef, watch } from 'vue';
import { refDebounced } from '@vueuse/core';
import { invoke } from '@tauri-apps/api/core';
import { open as openFileDialog } from '@tauri-apps/plugin-dialog';
import { toast } from 'vue-sonner';
import {
  AlertCircleIcon,
  AlertTriangleIcon,
  CheckCircle2Icon,
  ClockIcon,
  ImageIcon,
  InfoIcon,
  Link2Icon,
  PlayIcon,
  PlusIcon,
  RefreshCwIcon,
  RotateCcwIcon,
  SaveIcon,
  SearchIcon,
  ShieldCheckIcon,
  SlidersHorizontalIcon,
  SquareIcon,
  Trash2Icon,
  UploadIcon,
  XCircleIcon,
} from '@lucide/vue';
import type { Game } from '@/types/types';
import { useGlobalState } from '@/composables/app-state';
import {
  ACTIVITY_KIND_OPTIONS,
  DEFAULT_APP_ID,
  buildActivityPayload,
  useCustomActivityStore,
  validateActivityConfig,
  type ActivityKindValue,
  type ActivityTemplate,
  type CustomActivityRpcStatus,
  type PartyPrivacyValue,
  type TimestampMode,
} from '@/composables/custom-activity';
import ActivityPreviewCard from '@/components/activity/ActivityPreviewCard.vue';
import ActivityTemplatesPanel from '@/components/activity/ActivityTemplatesPanel.vue';
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import {
  Card,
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
import {
  Field,
  FieldContent,
  FieldDescription,
  FieldGroup,
  FieldLabel,
} from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Separator } from '@/components/ui/separator';
import { Spinner } from '@/components/ui/spinner';
import { Switch } from '@/components/ui/switch';
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';

const { addLog } = useGlobalState();
const {
  draft,
  userTemplates,
  allTemplates,
  rpcStatus,
  activeTemplateName,
  selectedTemplateId,
  applyTemplate,
  saveUserTemplate,
  updateUserTemplate,
  duplicateTemplate,
  deleteUserTemplate,
  resetDraft,
} = useCustomActivityStore();

const isBusy = ref(false);
const errorMessage = ref<string | null>(null);
const editorTab = ref<'general' | 'assets' | 'time-party' | 'buttons'>('general');

interface RustImageValidationResult {
  valid: boolean;
  status: 'valid' | 'warning' | 'invalid';
  message: string;
  content_type: string | null;
  size_bytes: number | null;
  warnings: string[];
}

interface ImageCheckState {
  status: 'idle' | 'checking' | 'valid' | 'warning' | 'invalid' | 'asset_key';
  message: string;
  warnings: string[];
  dimensions: string | null;
}

function emptyImageCheck(): ImageCheckState {
  return { status: 'idle', message: '', warnings: [], dimensions: null };
}

const largeImageCheck = ref<ImageCheckState>(emptyImageCheck());
const smallImageCheck = ref<ImageCheckState>(emptyImageCheck());
const uploadingLarge = ref(false);
const uploadingSmall = ref(false);

async function handleUploadImage(target: 'large' | 'small') {
  const uploadingRef = target === 'large' ? uploadingLarge : uploadingSmall;
  if (uploadingRef.value) return;

  try {
    const selected = await openFileDialog({
      multiple: false,
      directory: false,
      title: target === 'large' ? 'Select Large Activity Image' : 'Select Small Activity Badge',
      filters: [
        {
          name: 'Images (PNG, JPG, WEBP, GIF)',
          extensions: ['png', 'jpg', 'jpeg', 'webp', 'gif'],
        },
      ],
    });

    if (!selected || typeof selected !== 'string') return;

    uploadingRef.value = true;
    const uploadedUrl = await invoke<string>('upload_activity_image', {
      file_path: selected,
    });

    if (target === 'large') {
      draft.value.largeImageKey = uploadedUrl;
    } else {
      draft.value.smallImageKey = uploadedUrl;
    }

    addLog('info', `Uploaded ${target} activity image: ${uploadedUrl}`);
    toast.success('Image uploaded', {
      description: 'Direct HTTPS link filled automatically.',
    });
    await runImageValidation(target);
  } catch (error) {
    const msg = error instanceof Error ? error.message : String(error);
    addLog('error', `Image upload failed: ${msg}`);
    toast.error('Image upload failed', { description: msg });
  } finally {
    uploadingRef.value = false;
  }
}

let largeCheckSeq = 0;
let smallCheckSeq = 0;
let largeDebounceTimer: ReturnType<typeof setTimeout> | null = null;
let smallDebounceTimer: ReturnType<typeof setTimeout> | null = null;

function looksLikeUrl(value: string): boolean {
  const lower = value.trim().toLowerCase();
  return (
    lower.startsWith('http://') ||
    lower.startsWith('https://') ||
    lower.startsWith('data:') ||
    lower.includes('://')
  );
}

function probeImageDimensions(url: string): Promise<{ width: number; height: number } | null> {
  return new Promise((resolve) => {
    const img = new Image();
    const timeout = setTimeout(() => {
      img.onload = null;
      img.onerror = null;
      resolve(null);
    }, 4000);

    img.onload = () => {
      clearTimeout(timeout);
      resolve({ width: img.naturalWidth, height: img.naturalHeight });
    };
    img.onerror = () => {
      clearTimeout(timeout);
      resolve(null);
    };
    img.src = url;
  });
}

async function runImageValidation(target: 'large' | 'small') {
  const raw = (target === 'large' ? draft.value.largeImageKey : draft.value.smallImageKey).trim();
  const stateRef = target === 'large' ? largeImageCheck : smallImageCheck;
  const seq = target === 'large' ? ++largeCheckSeq : ++smallCheckSeq;

  if (!raw) {
    stateRef.value = emptyImageCheck();
    return;
  }

  if (!looksLikeUrl(raw)) {
    if (raw.length > 32) {
      stateRef.value = {
        status: 'invalid',
        message: `Asset key is ${raw.length} chars — Discord limits Developer Portal asset keys to 32 characters. If this is a link, start it with https://.`,
        warnings: [],
        dimensions: null,
      };
    } else {
      stateRef.value = {
        status: 'asset_key',
        message: `Developer Portal asset key (${raw.length}/32 chars). Make sure "${raw}" exists in your Discord app's Art Assets.`,
        warnings: [],
        dimensions: null,
      };
    }
    return;
  }

  stateRef.value = {
    status: 'checking',
    message: 'Checking Discord RPC compatibility...',
    warnings: [],
    dimensions: null,
  };

  try {
    const result = await invoke<RustImageValidationResult>('validate_discord_image_url', {
      url: raw,
    });

    if (seq !== (target === 'large' ? largeCheckSeq : smallCheckSeq)) return;

    const warnings = [...result.warnings];
    let dimensions: string | null = null;
    let finalStatus: ImageCheckState['status'] = result.status;

    if (result.valid) {
      const dims = await probeImageDimensions(raw);
      if (seq !== (target === 'large' ? largeCheckSeq : smallCheckSeq)) return;

      if (dims && dims.width > 0 && dims.height > 0) {
        dimensions = `${dims.width}×${dims.height}`;
        if (dims.width < 128 || dims.height < 128) {
          warnings.push('Low resolution (< 128px) — Discord recommends at least 512×512.');
          finalStatus = 'warning';
        }
        const ratio = Math.max(dims.width / dims.height, dims.height / dims.width);
        if (ratio > 1.8) {
          warnings.push('Non-square aspect ratio — Discord will center-crop this image into a square.');
          finalStatus = 'warning';
        }
      }
    }

    stateRef.value = {
      status: finalStatus,
      message: result.message,
      warnings,
      dimensions,
    };
  } catch (error) {
    if (seq !== (target === 'large' ? largeCheckSeq : smallCheckSeq)) return;
    const msg = error instanceof Error ? error.message : String(error);
    stateRef.value = {
      status: 'invalid',
      message: `Validation error: ${msg}`,
      warnings: [],
      dimensions: null,
    };
  }
}

watch(
  () => draft.value.largeImageKey,
  (val) => {
    if (largeDebounceTimer) clearTimeout(largeDebounceTimer);
    if (!val.trim()) {
      largeImageCheck.value = emptyImageCheck();
      return;
    }
    largeDebounceTimer = setTimeout(() => {
      runImageValidation('large');
    }, 550);
  },
);

watch(
  () => draft.value.smallImageKey,
  (val) => {
    if (smallDebounceTimer) clearTimeout(smallDebounceTimer);
    if (!val.trim()) {
      smallImageCheck.value = emptyImageCheck();
      return;
    }
    smallDebounceTimer = setTimeout(() => {
      runImageValidation('small');
    }, 550);
  },
);

onBeforeUnmount(() => {
  if (largeDebounceTimer) clearTimeout(largeDebounceTimer);
  if (smallDebounceTimer) clearTimeout(smallDebounceTimer);
});

const POPULAR_APPS: Array<{ id: string; name: string }> = [
  { id: '1442729602559643668', name: 'Firefox' },
  { id: '700136079562375258', name: 'VALORANT' },
  { id: '1402418491272986635', name: 'Minecraft' },
  { id: '1158877933042143272', name: 'Counter-Strike 2' },
  { id: '1402418696126992445', name: 'League of Legends' },
  { id: '1124352333376147466', name: 'Godot Engine' },
  { id: '363445589247131668', name: 'Roblox' },
];

const catalogSearch = shallowRef('');
const debouncedCatalogSearch = refDebounced(catalogSearch, 150);
const catalogResults = shallowRef<Array<{ id: string; name: string }>>([]);
let catalogSearchSeq = 0;

async function ensureCatalogLoaded() {
  try {
    await invoke('init_gamelist');
  } catch {
    // Fallback to popular apps only
  }
}

watch(debouncedCatalogSearch, async (rawQuery) => {
  const q = rawQuery.trim();
  const seq = ++catalogSearchSeq;
  if (!q) {
    catalogResults.value = [];
    return;
  }

  try {
    const matches = await invoke<Game[]>('search_games', {
      query: q,
      limit: 6,
    });
    if (seq === catalogSearchSeq) {
      if (matches.length > 0) {
        catalogResults.value = matches.map((g) => ({ id: String(g.id), name: g.name }));
      } else {
        const lower = q.toLowerCase();
        catalogResults.value = POPULAR_APPS.filter(
          (app) => app.name.toLowerCase().includes(lower) || app.id.includes(lower),
        ).slice(0, 6);
      }
    }
  } catch {
    if (seq === catalogSearchSeq) {
      const lower = q.toLowerCase();
      catalogResults.value = POPULAR_APPS.filter(
        (app) => app.name.toLowerCase().includes(lower) || app.id.includes(lower),
      ).slice(0, 6);
    }
  }
});

function selectCatalogApp(app: { id: string; name: string }) {
  draft.value.appId = app.id;
  draft.value.displayName = app.name;
  catalogSearch.value = '';
  toast.success(`Selected "${app.name}"`);
}

const selectedUserTemplate = computed(() =>
  userTemplates.value.find((t) => t.id === selectedTemplateId.value) ?? null,
);

async function syncRpcStatus() {
  try {
    const status = await invoke<CustomActivityRpcStatus>('get_custom_activity_status');
    rpcStatus.value = status;
  } catch (error) {
    const msg = error instanceof Error ? error.message : String(error);
    addLog('warning', `Unable to read custom RPC status: ${msg}`);
  }
}

async function handleStartOrUpdate(labelOverride?: string) {
  errorMessage.value = null;
  const validationError = validateActivityConfig(draft.value);
  if (validationError) {
    errorMessage.value = validationError;
    toast.error('Invalid activity settings', { description: validationError });
    return;
  }

  if (draft.value.largeImageKey.trim() && largeImageCheck.value.status === 'invalid') {
    const msg = `Large Image is not compatible with Discord: ${largeImageCheck.value.message}`;
    errorMessage.value = msg;
    toast.error('Invalid Large Image', { description: largeImageCheck.value.message });
    return;
  }

  if (draft.value.smallImageKey.trim() && smallImageCheck.value.status === 'invalid') {
    const msg = `Small Image is not compatible with Discord: ${smallImageCheck.value.message}`;
    errorMessage.value = msg;
    toast.error('Invalid Small Image', { description: smallImageCheck.value.message });
    return;
  }

  isBusy.value = true;
  const wasConnected = rpcStatus.value.connected;

  try {
    const payload = buildActivityPayload(draft.value);
    const status = await invoke<CustomActivityRpcStatus>('start_custom_activity', {
      activity_json: JSON.stringify(payload),
    });
    rpcStatus.value = status;
    activeTemplateName.value =
      labelOverride ||
      draft.value.displayName.trim() ||
      draft.value.details.trim() ||
      'Custom Activity';

    const actionText = wasConnected ? 'Updated live Discord activity' : 'Started custom Discord activity';
    addLog('info', `${actionText} (App ID: ${status.app_id})`);

    const sentLarge = draft.value.largeImageKey.trim();
    const sentSmall = draft.value.smallImageKey.trim();
    if (sentLarge && !status.accepted_large_image) {
      const reason =
        'Discord accepted the activity, but rejected/dropped the Large Image. Try a direct i.imgur.com / GitHub raw PNG/JPG link, or upload the image to your Discord Developer Portal app Art Assets.';
      largeImageCheck.value = {
        status: 'warning',
        message: 'Discord did not accept this Large Image.',
        warnings: [reason],
        dimensions: largeImageCheck.value.dimensions,
      };
      addLog('warning', `Discord dropped Large Image (${sentLarge})`);
      toast.warning('Discord rejected Large Image', { description: reason });
    } else if (sentSmall && !status.accepted_small_image) {
      const reason =
        'Discord accepted the activity, but rejected/dropped the Small Image. Try a direct PNG/JPG link or a Developer Portal Art Asset key.';
      smallImageCheck.value = {
        status: 'warning',
        message: 'Discord did not accept this Small Image.',
        warnings: [reason],
        dimensions: smallImageCheck.value.dimensions,
      };
      addLog('warning', `Discord dropped Small Image (${sentSmall})`);
      toast.warning('Discord rejected Small Image', { description: reason });
    } else {
      toast.success(actionText, {
        description: status.username ? `Connected as ${status.username}` : undefined,
      });
    }
  } catch (error) {
    const msg = error instanceof Error ? error.message : String(error);
    errorMessage.value = msg;
    addLog('error', `Custom activity failed: ${msg}`);
    toast.error('Failed to connect to Discord', {
      description: msg,
    });
  } finally {
    isBusy.value = false;
  }
}

async function handleStop() {
  errorMessage.value = null;
  isBusy.value = true;
  try {
    await invoke('stop_custom_activity');
    rpcStatus.value = { connected: false, app_id: null, username: null };
    activeTemplateName.value = null;
    addLog('info', 'Stopped custom Discord activity');
    toast.info('Custom activity stopped');
  } catch (error) {
    const msg = error instanceof Error ? error.message : String(error);
    errorMessage.value = msg;
    addLog('error', `Failed to stop custom activity: ${msg}`);
    toast.error('Failed to stop activity', { description: msg });
  } finally {
    isBusy.value = false;
  }
}

function handleKindChange(value: unknown) {
  const numeric = Number(value);
  if (numeric === 0 || numeric === 2 || numeric === 3 || numeric === 5) {
    draft.value.activityKind = numeric as ActivityKindValue;
  }
}

function handleTimestampModeChange(value: unknown) {
  if (
    value === 'none' ||
    value === 'elapsed_now' ||
    value === 'elapsed_offset' ||
    value === 'countdown'
  ) {
    draft.value.timestampMode = value as TimestampMode;
  }
}

function handlePartyPrivacyChange(value: unknown) {
  const numeric = Number(value);
  if (numeric === 0 || numeric === 1) {
    draft.value.partyPrivacy = numeric as PartyPrivacyValue;
  }
}

function addButton() {
  if (draft.value.buttons.length >= 2) return;
  draft.value.buttons = [...draft.value.buttons, { label: '', url: 'https://' }];
}

function removeButton(index: number) {
  draft.value.buttons = draft.value.buttons.filter((_, idx) => idx !== index);
}

function handleApplyTemplate(template: ActivityTemplate) {
  applyTemplate(template);
  errorMessage.value = null;
  toast.success(`Loaded "${template.name}"`);
}

async function handleApplyAndRun(template: ActivityTemplate) {
  applyTemplate(template);
  await handleStartOrUpdate(template.name);
}

function handleSaveNewTemplate(name: string, description: string) {
  const saved = saveUserTemplate(name, description);
  toast.success(`Saved template "${saved.name}"`);
}

function handleUpdateSelectedTemplate() {
  if (!selectedUserTemplate.value) return;
  const ok = updateUserTemplate(selectedUserTemplate.value.id);
  if (ok) {
    toast.success(`Updated template "${selectedUserTemplate.value.name}"`);
  }
}

function handleDuplicateTemplate(template: ActivityTemplate) {
  const copy = duplicateTemplate(template);
  toast.success(`Duplicated as "${copy.name}"`);
}

function handleDeleteTemplate(id: string) {
  deleteUserTemplate(id);
  toast.info('Template deleted');
}

function handleResetDraft() {
  resetDraft();
  errorMessage.value = null;
  toast.info('Reset editor to default values');
}

onMounted(() => {
  syncRpcStatus();
  if (draft.value.largeImageKey.trim()) {
    runImageValidation('large');
  }
  if (draft.value.smallImageKey.trim()) {
    runImageValidation('small');
  }
});
</script>

<template>
  <div class="mx-auto flex max-w-6xl flex-col gap-6 px-4 py-6 sm:px-6">
    <!-- Page Header -->
    <div class="flex flex-col gap-4 sm:flex-row sm:items-center sm:justify-between">
      <div class="flex flex-col gap-1">
        <h1 class="text-2xl font-semibold tracking-tight text-foreground">
          Custom Activity Studio
        </h1>
        <p class="text-sm text-muted-foreground">
          Customize every part of your Discord Rich Presence, preview it live, and switch between templates.
        </p>
      </div>

      <div class="flex flex-wrap items-center gap-2">
        <Button
          variant="outline"
          size="sm"
          :disabled="isBusy"
          @click="handleResetDraft"
        >
          <RotateCcwIcon data-icon="inline-start" />
          Reset
        </Button>

        <Button
          v-if="rpcStatus.connected"
          variant="destructive"
          size="sm"
          :disabled="isBusy"
          @click="handleStop"
        >
          <SquareIcon data-icon="inline-start" />
          Stop
        </Button>

        <Button
          size="sm"
          :disabled="isBusy"
          @click="handleStartOrUpdate()"
        >
          <Spinner v-if="isBusy" data-icon="inline-start" />
          <RefreshCwIcon v-else-if="rpcStatus.connected" data-icon="inline-start" />
          <PlayIcon v-else data-icon="inline-start" />
          {{ rpcStatus.connected ? 'Update Live' : 'Start Activity' }}
        </Button>
      </div>
    </div>

    <!-- Error Alert -->
    <Alert v-if="errorMessage" variant="destructive">
      <AlertCircleIcon class="size-4" />
      <AlertTitle>Activity Error</AlertTitle>
      <AlertDescription>
        {{ errorMessage }}
      </AlertDescription>
    </Alert>

    <!-- Main Editor + Live Preview Grid -->
    <div class="grid items-start gap-6 lg:grid-cols-[minmax(0,1fr)_340px]">
      <!-- Left: Full Customization Tabs -->
      <Card>
        <CardHeader>
          <div class="flex flex-wrap items-center justify-between gap-2">
            <div class="flex flex-col gap-1">
              <CardTitle>Activity Configuration</CardTitle>
              <CardDescription>
                Fine-tune text, artwork, timers, party size, and clickable buttons.
              </CardDescription>
            </div>
            <Button
              v-if="selectedUserTemplate"
              variant="outline"
              size="sm"
              @click="handleUpdateSelectedTemplate"
            >
              <SaveIcon data-icon="inline-start" />
              Update "{{ selectedUserTemplate.name }}"
            </Button>
          </div>
        </CardHeader>

        <CardContent>
          <Tabs v-model="editorTab" class="flex flex-col gap-4">
            <TabsList class="grid !h-auto w-full grid-cols-2 gap-1 sm:grid-cols-4">
              <TabsTrigger value="general" class="gap-1.5">
                <SlidersHorizontalIcon class="size-3.5" />
                <span>General</span>
              </TabsTrigger>
              <TabsTrigger value="assets" class="gap-1.5">
                <ImageIcon class="size-3.5" />
                <span>Assets</span>
              </TabsTrigger>
              <TabsTrigger value="time-party" class="gap-1.5">
                <ClockIcon class="size-3.5" />
                <span>Time &amp; Party</span>
              </TabsTrigger>
              <TabsTrigger value="buttons" class="gap-1.5">
                <Link2Icon class="size-3.5" />
                <span>Buttons</span>
                <Badge v-if="draft.buttons.length > 0" variant="secondary" class="ml-0.5 px-1.5 text-[10px]">
                  {{ draft.buttons.length }}
                </Badge>
              </TabsTrigger>
            </TabsList>

            <!-- General Tab -->
            <TabsContent value="general" class="mt-0 flex flex-col gap-4">
              <FieldGroup>
                <Field>
                  <FieldLabel for="rpc-app-id">Discord Application ID</FieldLabel>
                  <FieldContent>
                    <div class="flex flex-col gap-2.5">
                      <div class="flex gap-2">
                        <Input
                          id="rpc-app-id"
                          v-model="draft.appId"
                          placeholder="e.g. 1442729602559643668"
                          class="font-mono"
                        />
                        <Button
                          variant="outline"
                          class="shrink-0"
                          @click="selectCatalogApp({ id: DEFAULT_APP_ID, name: 'Firefox' })"
                        >
                          Default
                        </Button>
                      </div>

                      <!-- Quick Popular Apps -->
                      <div class="flex flex-wrap gap-1.5">
                        <Button
                          v-for="app in POPULAR_APPS"
                          :key="app.id"
                          type="button"
                          size="sm"
                          :variant="draft.appId === app.id ? 'secondary' : 'outline'"
                          class="h-7 px-2.5 text-xs"
                          @click="selectCatalogApp(app)"
                        >
                          {{ app.name }}
                        </Button>
                      </div>

                      <!-- Search any game/app from Discord catalog -->
                      <div class="relative">
                        <SearchIcon class="pointer-events-none absolute top-1/2 left-2.5 size-3.5 -translate-y-1/2 text-muted-foreground" />
                        <Input
                          v-model="catalogSearch"
                          placeholder="Search any game/app from catalog to auto-fill App ID..."
                          class="h-8 pl-8 text-xs"
                          aria-label="Search Discord catalog for Application ID"
                          @focus="ensureCatalogLoaded"
                        />
                      </div>

                      <div
                        v-if="catalogResults.length > 0"
                        class="flex flex-col divide-y divide-border overflow-hidden rounded-lg border border-border bg-card"
                      >
                        <button
                          v-for="app in catalogResults"
                          :key="app.id"
                          type="button"
                          class="flex items-center justify-between gap-2 px-3 py-2 text-left text-xs transition-colors hover:bg-accent"
                          @click="selectCatalogApp(app)"
                        >
                          <span class="truncate font-medium text-foreground">{{ app.name }}</span>
                          <span class="shrink-0 font-mono text-[11px] text-muted-foreground">{{ app.id }}</span>
                        </button>
                      </div>
                    </div>
                  </FieldContent>
                  <FieldDescription>
                    Discord shows the registered name of this Application ID as the activity title. Pick an app above, or create a free app in the Discord Developer Portal for any custom title.
                  </FieldDescription>
                </Field>

                <Field>
                  <FieldLabel for="rpc-display-name">Preview Title</FieldLabel>
                  <FieldContent>
                    <Input
                      id="rpc-display-name"
                      v-model="draft.displayName"
                      placeholder="e.g. Visual Studio Code"
                      maxlength="64"
                    />
                  </FieldContent>
                  <FieldDescription>
                    Used in the local preview card and sidebar indicator.
                  </FieldDescription>
                </Field>

                <Field>
                  <FieldLabel>Activity Type</FieldLabel>
                  <FieldContent>
                    <ToggleGroup
                      type="single"
                      variant="outline"
                      :model-value="String(draft.activityKind)"
                      class="flex flex-wrap justify-start"
                      @update:model-value="handleKindChange"
                    >
                      <ToggleGroupItem
                        v-for="opt in ACTIVITY_KIND_OPTIONS"
                        :key="opt.value"
                        :value="String(opt.value)"
                      >
                        {{ opt.label }}
                      </ToggleGroupItem>
                    </ToggleGroup>
                  </FieldContent>
                </Field>

                <div class="grid gap-4 sm:grid-cols-2">
                  <Field>
                    <div class="flex items-center justify-between">
                      <FieldLabel for="rpc-details">Details (Line 1)</FieldLabel>
                      <span class="font-mono text-[11px] text-muted-foreground">
                        {{ draft.details.length }}/128
                      </span>
                    </div>
                    <FieldContent>
                      <Input
                        id="rpc-details"
                        v-model="draft.details"
                        placeholder="What are you doing?"
                        maxlength="128"
                      />
                    </FieldContent>
                  </Field>

                  <Field>
                    <div class="flex items-center justify-between">
                      <FieldLabel for="rpc-state">State (Line 2)</FieldLabel>
                      <span class="font-mono text-[11px] text-muted-foreground">
                        {{ draft.state.length }}/128
                      </span>
                    </div>
                    <FieldContent>
                      <Input
                        id="rpc-state"
                        v-model="draft.state"
                        placeholder="Party status or subtitle"
                        maxlength="128"
                      />
                    </FieldContent>
                  </Field>
                </div>
              </FieldGroup>
            </TabsContent>

            <!-- Assets Tab -->
            <TabsContent value="assets" class="mt-0 flex flex-col gap-4">
              <FieldGroup>
                <div class="grid gap-4 sm:grid-cols-2">
                  <Field>
                    <FieldLabel for="rpc-large-key">Large Image (URL or Asset Key)</FieldLabel>
                    <FieldContent>
                      <div class="flex flex-wrap gap-2 sm:flex-nowrap">
                        <Input
                          id="rpc-large-key"
                          v-model="draft.largeImageKey"
                          placeholder="https://... or asset_key"
                          class="min-w-0 flex-1"
                        />
                        <div class="flex shrink-0 gap-1.5">
                          <Button
                            type="button"
                            variant="outline"
                            class="shrink-0"
                            :disabled="uploadingLarge"
                            @click="handleUploadImage('large')"
                          >
                            <Spinner v-if="uploadingLarge" data-icon="inline-start" />
                            <UploadIcon v-else data-icon="inline-start" />
                            Upload
                          </Button>
                          <Button
                            type="button"
                            variant="outline"
                            class="shrink-0"
                            :disabled="!draft.largeImageKey.trim() || largeImageCheck.status === 'checking' || uploadingLarge"
                            @click="runImageValidation('large')"
                          >
                            <Spinner v-if="largeImageCheck.status === 'checking'" data-icon="inline-start" />
                            <ShieldCheckIcon v-else data-icon="inline-start" />
                            Check
                          </Button>
                        </div>
                      </div>
                    </FieldContent>
                    <FieldDescription>
                      Paste a direct HTTPS image URL (PNG, JPG, WEBP, GIF) or an uploaded Developer Portal asset key.
                    </FieldDescription>

                    <div
                      v-if="largeImageCheck.status !== 'idle'"
                      class="mt-2 flex flex-col gap-1.5 rounded-lg border p-2.5 text-xs"
                      :class="{
                        'border-border bg-muted/40 text-muted-foreground': largeImageCheck.status === 'checking' || largeImageCheck.status === 'asset_key',
                        'border-emerald-500/30 bg-emerald-500/10 text-emerald-600 dark:text-emerald-400': largeImageCheck.status === 'valid',
                        'border-amber-500/30 bg-amber-500/10 text-amber-600 dark:text-amber-400': largeImageCheck.status === 'warning',
                        'border-destructive/40 bg-destructive/10 text-destructive': largeImageCheck.status === 'invalid',
                      }"
                    >
                      <div class="flex items-start gap-2">
                        <Spinner v-if="largeImageCheck.status === 'checking'" class="mt-0.5 size-3.5 shrink-0" />
                        <CheckCircle2Icon v-else-if="largeImageCheck.status === 'valid'" class="mt-0.5 size-3.5 shrink-0" />
                        <AlertTriangleIcon v-else-if="largeImageCheck.status === 'warning'" class="mt-0.5 size-3.5 shrink-0" />
                        <XCircleIcon v-else-if="largeImageCheck.status === 'invalid'" class="mt-0.5 size-3.5 shrink-0" />
                        <InfoIcon v-else class="mt-0.5 size-3.5 shrink-0" />
                        <div class="flex min-w-0 flex-1 flex-col gap-1">
                          <div class="flex flex-wrap items-center gap-1.5">
                            <span>{{ largeImageCheck.message }}</span>
                            <Badge v-if="largeImageCheck.dimensions" variant="outline" class="font-mono text-[10px]">
                              {{ largeImageCheck.dimensions }}
                            </Badge>
                          </div>
                          <ul v-if="largeImageCheck.warnings.length > 0" class="list-disc space-y-0.5 pl-4 text-[11px] opacity-90">
                            <li v-for="(w, i) in largeImageCheck.warnings" :key="i">{{ w }}</li>
                          </ul>
                        </div>
                      </div>
                    </div>
                  </Field>

                  <Field>
                    <FieldLabel for="rpc-large-text">Large Image Hover Text</FieldLabel>
                    <FieldContent>
                      <Input
                        id="rpc-large-text"
                        v-model="draft.largeImageText"
                        placeholder="Tooltip on hover"
                        maxlength="128"
                      />
                    </FieldContent>
                  </Field>
                </div>

                <Separator />

                <div class="grid gap-4 sm:grid-cols-2">
                  <Field>
                    <FieldLabel for="rpc-small-key">Small Image Badge (URL or Key)</FieldLabel>
                    <FieldContent>
                      <div class="flex flex-wrap gap-2 sm:flex-nowrap">
                        <Input
                          id="rpc-small-key"
                          v-model="draft.smallImageKey"
                          placeholder="https://... or small_icon"
                          class="min-w-0 flex-1"
                        />
                        <div class="flex shrink-0 gap-1.5">
                          <Button
                            type="button"
                            variant="outline"
                            class="shrink-0"
                            :disabled="uploadingSmall"
                            @click="handleUploadImage('small')"
                          >
                            <Spinner v-if="uploadingSmall" data-icon="inline-start" />
                            <UploadIcon v-else data-icon="inline-start" />
                            Upload
                          </Button>
                          <Button
                            type="button"
                            variant="outline"
                            class="shrink-0"
                            :disabled="!draft.smallImageKey.trim() || smallImageCheck.status === 'checking' || uploadingSmall"
                            @click="runImageValidation('small')"
                          >
                            <Spinner v-if="smallImageCheck.status === 'checking'" data-icon="inline-start" />
                            <ShieldCheckIcon v-else data-icon="inline-start" />
                            Check
                          </Button>
                        </div>
                      </div>
                    </FieldContent>
                    <FieldDescription>
                      Shown as a circular badge at the bottom-right corner of the large image.
                    </FieldDescription>

                    <div
                      v-if="smallImageCheck.status !== 'idle'"
                      class="mt-2 flex flex-col gap-1.5 rounded-lg border p-2.5 text-xs"
                      :class="{
                        'border-border bg-muted/40 text-muted-foreground': smallImageCheck.status === 'checking' || smallImageCheck.status === 'asset_key',
                        'border-emerald-500/30 bg-emerald-500/10 text-emerald-600 dark:text-emerald-400': smallImageCheck.status === 'valid',
                        'border-amber-500/30 bg-amber-500/10 text-amber-600 dark:text-amber-400': smallImageCheck.status === 'warning',
                        'border-destructive/40 bg-destructive/10 text-destructive': smallImageCheck.status === 'invalid',
                      }"
                    >
                      <div class="flex items-start gap-2">
                        <Spinner v-if="smallImageCheck.status === 'checking'" class="mt-0.5 size-3.5 shrink-0" />
                        <CheckCircle2Icon v-else-if="smallImageCheck.status === 'valid'" class="mt-0.5 size-3.5 shrink-0" />
                        <AlertTriangleIcon v-else-if="smallImageCheck.status === 'warning'" class="mt-0.5 size-3.5 shrink-0" />
                        <XCircleIcon v-else-if="smallImageCheck.status === 'invalid'" class="mt-0.5 size-3.5 shrink-0" />
                        <InfoIcon v-else class="mt-0.5 size-3.5 shrink-0" />
                        <div class="flex min-w-0 flex-1 flex-col gap-1">
                          <div class="flex flex-wrap items-center gap-1.5">
                            <span>{{ smallImageCheck.message }}</span>
                            <Badge v-if="smallImageCheck.dimensions" variant="outline" class="font-mono text-[10px]">
                              {{ smallImageCheck.dimensions }}
                            </Badge>
                          </div>
                          <ul v-if="smallImageCheck.warnings.length > 0" class="list-disc space-y-0.5 pl-4 text-[11px] opacity-90">
                            <li v-for="(w, i) in smallImageCheck.warnings" :key="i">{{ w }}</li>
                          </ul>
                        </div>
                      </div>
                    </div>
                  </Field>

                  <Field>
                    <FieldLabel for="rpc-small-text">Small Image Hover Text</FieldLabel>
                    <FieldContent>
                      <Input
                        id="rpc-small-text"
                        v-model="draft.smallImageText"
                        placeholder="Badge tooltip on hover"
                        maxlength="128"
                      />
                    </FieldContent>
                  </Field>
                </div>
              </FieldGroup>
            </TabsContent>

            <!-- Time & Party Tab -->
            <TabsContent value="time-party" class="mt-0 flex flex-col gap-4">
              <FieldGroup>
                <Field>
                  <FieldLabel>Timestamp Mode</FieldLabel>
                  <FieldContent>
                    <ToggleGroup
                      type="single"
                      variant="outline"
                      :model-value="draft.timestampMode"
                      class="flex flex-wrap justify-start"
                      @update:model-value="handleTimestampModeChange"
                    >
                      <ToggleGroupItem value="none">None</ToggleGroupItem>
                      <ToggleGroupItem value="elapsed_now">Elapsed (Now)</ToggleGroupItem>
                      <ToggleGroupItem value="elapsed_offset">Custom Elapsed</ToggleGroupItem>
                      <ToggleGroupItem value="countdown">Countdown</ToggleGroupItem>
                    </ToggleGroup>
                  </FieldContent>
                </Field>

                <div
                  v-if="draft.timestampMode === 'elapsed_offset'"
                  class="grid gap-4 rounded-lg border border-border bg-muted/30 p-4 sm:grid-cols-2"
                >
                  <Field>
                    <FieldLabel for="rpc-elapsed-hours">Hours Ago</FieldLabel>
                    <FieldContent>
                      <Input
                        id="rpc-elapsed-hours"
                        v-model.number="draft.elapsedHours"
                        type="number"
                        min="0"
                        max="999"
                      />
                    </FieldContent>
                  </Field>
                  <Field>
                    <FieldLabel for="rpc-elapsed-mins">Minutes Ago</FieldLabel>
                    <FieldContent>
                      <Input
                        id="rpc-elapsed-mins"
                        v-model.number="draft.elapsedMinutes"
                        type="number"
                        min="0"
                        max="59"
                      />
                    </FieldContent>
                  </Field>
                </div>

                <div
                  v-if="draft.timestampMode === 'countdown'"
                  class="rounded-lg border border-border bg-muted/30 p-4"
                >
                  <Field>
                    <FieldLabel for="rpc-countdown-mins">Minutes Remaining</FieldLabel>
                    <FieldContent>
                      <Input
                        id="rpc-countdown-mins"
                        v-model.number="draft.countdownMinutes"
                        type="number"
                        min="1"
                        max="1440"
                        class="sm:max-w-44"
                      />
                    </FieldContent>
                    <FieldDescription>
                      Discord will display a live countdown ending after this duration.
                    </FieldDescription>
                  </Field>
                </div>

                <Separator />

                <div class="flex items-center justify-between gap-4">
                  <div class="flex flex-col gap-0.5">
                    <span class="text-sm font-medium text-foreground">Enable Party Size</span>
                    <span class="text-xs text-muted-foreground">
                      Displays party count next to your State line (e.g. "3 of 5").
                    </span>
                  </div>
                  <Switch
                    :model-value="draft.partyEnabled"
                    aria-label="Enable party size"
                    @update:model-value="(v) => (draft.partyEnabled = Boolean(v))"
                  />
                </div>

                <div
                  v-if="draft.partyEnabled"
                  class="grid gap-4 rounded-lg border border-border bg-muted/30 p-4 sm:grid-cols-2"
                >
                  <Field>
                    <FieldLabel for="rpc-party-size">Current Size</FieldLabel>
                    <FieldContent>
                      <Input
                        id="rpc-party-size"
                        v-model.number="draft.partySize"
                        type="number"
                        min="1"
                        max="99"
                      />
                    </FieldContent>
                  </Field>

                  <Field>
                    <FieldLabel for="rpc-party-max">Max Size</FieldLabel>
                    <FieldContent>
                      <Input
                        id="rpc-party-max"
                        v-model.number="draft.partyMax"
                        type="number"
                        min="1"
                        max="99"
                      />
                    </FieldContent>
                  </Field>

                  <Field>
                    <FieldLabel for="rpc-party-id">Party ID (optional)</FieldLabel>
                    <FieldContent>
                      <Input
                        id="rpc-party-id"
                        v-model="draft.partyId"
                        placeholder="dqc-party-session"
                        maxlength="64"
                      />
                    </FieldContent>
                  </Field>

                  <Field>
                    <FieldLabel>Party Privacy</FieldLabel>
                    <FieldContent>
                      <ToggleGroup
                        type="single"
                        variant="outline"
                        :model-value="String(draft.partyPrivacy)"
                        @update:model-value="handlePartyPrivacyChange"
                      >
                        <ToggleGroupItem value="0">Private</ToggleGroupItem>
                        <ToggleGroupItem value="1">Public</ToggleGroupItem>
                      </ToggleGroup>
                    </FieldContent>
                  </Field>
                </div>

                <div class="flex items-center justify-between gap-4 pt-1">
                  <div class="flex flex-col gap-0.5">
                    <span class="text-sm font-medium text-foreground">Instanced Session</span>
                    <span class="text-xs text-muted-foreground">
                      Marks the activity as a joinable match or active session.
                    </span>
                  </div>
                  <Switch
                    :model-value="draft.instance"
                    aria-label="Instanced session"
                    @update:model-value="(v) => (draft.instance = Boolean(v))"
                  />
                </div>
              </FieldGroup>
            </TabsContent>

            <!-- Buttons Tab -->
            <TabsContent value="buttons" class="mt-0 flex flex-col gap-4">
              <div class="flex flex-wrap items-center justify-between gap-2">
                <p class="text-xs text-muted-foreground">
                  Discord allows up to 2 clickable buttons on your Rich Presence card.
                </p>
                <Button
                  size="sm"
                  variant="outline"
                  :disabled="draft.buttons.length >= 2"
                  @click="addButton"
                >
                  <PlusIcon data-icon="inline-start" />
                  Add Button ({{ draft.buttons.length }}/2)
                </Button>
              </div>

              <Empty v-if="draft.buttons.length === 0" class="py-8">
                <EmptyHeader>
                  <EmptyMedia variant="icon">
                    <Link2Icon />
                  </EmptyMedia>
                  <EmptyTitle>No custom buttons</EmptyTitle>
                  <EmptyDescription>
                    Add up to 2 clickable links (e.g. Portfolio, GitHub, Stream, or Discord Invite).
                  </EmptyDescription>
                </EmptyHeader>
              </Empty>

              <div v-else class="flex flex-col gap-3">
                <div
                  v-for="(btn, idx) in draft.buttons"
                  :key="idx"
                  class="flex flex-col gap-3 rounded-lg border border-border bg-muted/30 p-4"
                >
                  <div class="flex items-center justify-between">
                    <span class="text-xs font-semibold text-foreground">
                      Button {{ idx + 1 }}
                    </span>
                    <Button
                      size="icon-sm"
                      variant="ghost"
                      class="text-destructive hover:text-destructive"
                      :aria-label="`Remove button ${idx + 1}`"
                      @click="removeButton(idx)"
                    >
                      <Trash2Icon />
                    </Button>
                  </div>

                  <div class="grid gap-3 sm:grid-cols-2">
                    <Field>
                      <FieldLabel :for="`rpc-btn-label-${idx}`">Button Label</FieldLabel>
                      <FieldContent>
                        <Input
                          :id="`rpc-btn-label-${idx}`"
                          v-model="btn.label"
                          placeholder="e.g. View GitHub"
                          maxlength="32"
                        />
                      </FieldContent>
                    </Field>
                    <Field>
                      <FieldLabel :for="`rpc-btn-url-${idx}`">Destination URL</FieldLabel>
                      <FieldContent>
                        <Input
                          :id="`rpc-btn-url-${idx}`"
                          v-model="btn.url"
                          placeholder="https://example.com"
                          type="url"
                        />
                      </FieldContent>
                    </Field>
                  </div>
                </div>
              </div>
            </TabsContent>
          </Tabs>
        </CardContent>
      </Card>

      <!-- Right: Sticky Live Preview -->
      <div class="flex flex-col gap-4 lg:sticky lg:top-6">
        <ActivityPreviewCard
          :config="draft"
          :rpc-status="rpcStatus"
        />

        <div class="flex gap-2">
          <Button
            class="flex-1"
            :disabled="isBusy"
            @click="handleStartOrUpdate()"
          >
            <Spinner v-if="isBusy" data-icon="inline-start" />
            <RefreshCwIcon v-else-if="rpcStatus.connected" data-icon="inline-start" />
            <PlayIcon v-else data-icon="inline-start" />
            {{ rpcStatus.connected ? 'Apply Changes Live' : 'Launch on Discord' }}
          </Button>
          <Button
            v-if="rpcStatus.connected"
            variant="destructive"
            :disabled="isBusy"
            @click="handleStop"
          >
            <SquareIcon />
          </Button>
        </div>
      </div>
    </div>

    <!-- Bottom: Templates Library -->
    <ActivityTemplatesPanel
      :templates="allTemplates"
      :selected-template-id="selectedTemplateId"
      :is-busy="isBusy"
      @apply="handleApplyTemplate"
      @apply-and-run="handleApplyAndRun"
      @duplicate="handleDuplicateTemplate"
      @delete="handleDeleteTemplate"
      @save-new="handleSaveNewTemplate"
    />
  </div>
</template>
