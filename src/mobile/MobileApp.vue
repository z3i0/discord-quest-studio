<script setup lang="ts">
import { computed, onMounted, ref } from 'vue';
import { useStorage } from '@vueuse/core';
import { invoke } from '@tauri-apps/api/core';
import { nanoid } from 'nanoid';
import { BUILT_IN_MOBILE_TEMPLATES, DEFAULT_MOBILE_ACTIVITY, cloneMobileActivity, normalizeDiscordApplicationId, validateMobileActivity, type MobileActivityConfig, type MobileActivityTemplate } from './activity-templates';
import {
  ActivityIcon,
  ClockIcon,
  Gamepad2Icon,
  HomeIcon,
  PlusIcon,
  RefreshCwIcon,
  SearchIcon,
  SettingsIcon,
  SparklesIcon,
  Trash2Icon,
  TrophyIcon,
} from '@lucide/vue';

type Tab = 'home' | 'quests' | 'games' | 'activity' | 'settings';
type QuestType = 'Play' | 'Stream' | 'Video' | 'Game Action' | 'Other';

interface QuestRecord {
  id: string;
  title: string;
  game: string;
  type: QuestType;
  requiredMinutes: number;
  recordedMinutes: number;
  expiresAt: string;
  notes: string;
  claimed: boolean;
  createdAt: string;
}

interface CatalogGame {
  id: string;
  name: string;
  aliases?: string[];
  executables?: Array<{ name: string; os: string; is_launcher?: boolean }>;
}

interface CatalogLoadResult {
  count: number;
  source: string;
}

interface InstalledAndroidApp {
  packageName: string;
  appName: string;
  isSystemApp: boolean;
}

const activeTab = ref<Tab>('home');
const quests = useStorage<QuestRecord[]>('dqs-mobile-quests-v1', []);
const activityDraft = useStorage<MobileActivityConfig>('dqs-mobile-presence-draft-v1', DEFAULT_MOBILE_ACTIVITY, undefined, { mergeDefaults: true });
const userTemplates = useStorage<MobileActivityTemplate[]>('dqs-mobile-activity-templates-v1', []);
const allTemplates = computed(() => [...userTemplates.value, ...BUILT_IN_MOBILE_TEMPLATES]);
const templateName = ref('');
const templateDescription = ref('');
const activityValidationError = computed(() => validateMobileActivity(activityDraft.value));
const activityValidationAttempted = ref(false);
const editingQuestId = ref<string | null>(null);

const questFormOpen = ref(false);
const questTitle = ref('');
const questGame = ref('');
const questType = ref<QuestType>('Play');
const questRequiredMinutes = ref(60);
const questExpiresAt = ref('');
const questNotes = ref('');

const catalogQuery = ref('');
const catalogResults = ref<CatalogGame[]>([]);
const catalogCount = ref(0);
const catalogSource = ref('Not loaded');
const catalogError = ref('');
const catalogBusy = ref(false);
const installedApps = ref<InstalledAndroidApp[]>([]);
const installedAppsBusy = ref(false);
const installedAppsError = ref('');
const discordAppInstalled = computed(() => installedApps.value.some((app) => app.packageName === 'com.discord'));
const questGuideError = ref('');
const presenceBusy = ref(false);
const presenceError = ref('');
const presenceStatus = ref({ available: false, initialized: false, published: false, message: 'Checking Discord Social SDK…' });
const platformLabel = ref('Android');
const storageLabel = ref('Local app storage');

const activeQuests = computed(() => quests.value.filter((quest) => !quest.claimed));
const claimedQuests = computed(() => quests.value.filter((quest) => quest.claimed));
const totalRecordedMinutes = computed(() =>
  quests.value.reduce((total, quest) => total + quest.recordedMinutes, 0),
);

const navItems: Array<{ id: Tab; label: string; icon: typeof HomeIcon }> = [
  { id: 'home', label: 'Home', icon: HomeIcon },
  { id: 'quests', label: 'Quests', icon: TrophyIcon },
  { id: 'games', label: 'Games', icon: Gamepad2Icon },
  { id: 'activity', label: 'Activity', icon: ActivityIcon },
  { id: 'settings', label: 'Settings', icon: SettingsIcon },
];

async function loadCatalog() {
  catalogBusy.value = true;
  catalogError.value = '';
  try {
    const result = await invoke<CatalogLoadResult>('init_gamelist');
    catalogCount.value = result.count;
    catalogSource.value = result.source;
  } catch (error) {
    catalogError.value = error instanceof Error ? error.message : String(error);
  } finally {
    catalogBusy.value = false;
  }
}


async function loadInstalledApps() {
  installedAppsBusy.value = true;
  installedAppsError.value = '';
  try {
    installedApps.value = await invoke<InstalledAndroidApp[]>('plugin:android-apps|list_launchable_apps');
  } catch (error) {
    installedAppsError.value = error instanceof Error ? error.message : String(error);
  } finally {
    installedAppsBusy.value = false;
  }
}

async function launchInstalledApp(app: InstalledAndroidApp) {
  try {
    await invoke('plugin:android-apps|launch_android_app', { packageName: app.packageName });
  } catch (error) {
    installedAppsError.value = error instanceof Error ? error.message : String(error);
  }
}

async function openDiscordForQuests() {
  questGuideError.value = '';
  try {
    await invoke('plugin:android-apps|launch_android_app', { packageName: 'com.discord' });
  } catch (error) {
    questGuideError.value = error instanceof Error ? error.message : String(error);
  }
}

async function searchCatalog() {
  catalogBusy.value = true;
  catalogError.value = '';
  try {
    if (catalogCount.value === 0) await loadCatalog();
    catalogResults.value = await invoke<CatalogGame[]>('search_games', {
      query: catalogQuery.value.trim(),
      limit: 30,
    });
  } catch (error) {
    catalogError.value = error instanceof Error ? error.message : String(error);
    catalogResults.value = [];
  } finally {
    catalogBusy.value = false;
  }
}

async function refreshCatalog() {
  catalogBusy.value = true;
  catalogError.value = '';
  try {
    const result = await invoke<CatalogLoadResult>('refresh_gamelist', { source: 'mirror' });
    catalogCount.value = result.count;
    catalogSource.value = result.source;
    await searchCatalog();
  } catch (error) {
    catalogError.value = error instanceof Error ? error.message : String(error);
  } finally {
    catalogBusy.value = false;
  }
}

function resetQuestForm() {
  editingQuestId.value = null;
  questTitle.value = '';
  questGame.value = '';
  questType.value = 'Play';
  questRequiredMinutes.value = 60;
  questExpiresAt.value = '';
  questNotes.value = '';
  questFormOpen.value = false;
}

function editQuest(quest: QuestRecord) {
  editingQuestId.value = quest.id;
  questTitle.value = quest.title;
  questGame.value = quest.game;
  questType.value = quest.type;
  questRequiredMinutes.value = quest.requiredMinutes;
  questExpiresAt.value = quest.expiresAt;
  questNotes.value = quest.notes;
  questFormOpen.value = true;
}

function createQuest() {
  const title = questTitle.value.trim();
  if (!title) return;
  const existing = editingQuestId.value ? quests.value.find((quest) => quest.id === editingQuestId.value) : null;
  if (existing) {
    existing.title = title;
    existing.game = questGame.value.trim();
    existing.type = questType.value;
    existing.requiredMinutes = Math.max(0, Number(questRequiredMinutes.value) || 0);
    existing.expiresAt = questExpiresAt.value;
    existing.notes = questNotes.value.trim();
  } else {
    quests.value.unshift({
      id: nanoid(),
      title,
      game: questGame.value.trim(),
      type: questType.value,
      requiredMinutes: Math.max(0, Number(questRequiredMinutes.value) || 0),
      recordedMinutes: 0,
      expiresAt: questExpiresAt.value,
      notes: questNotes.value.trim(),
      claimed: false,
      createdAt: new Date().toISOString(),
    });
  }
  resetQuestForm();
}

function recordMinutes(quest: QuestRecord, minutes: number) {
  quest.recordedMinutes = Math.max(0, quest.recordedMinutes + minutes);
}

function removeQuest(quest: QuestRecord) {
  if (!window.confirm(`Delete "${quest.title}"?`)) return;
  quests.value = quests.value.filter((item) => item.id !== quest.id);
}

function exportLocalData() {
  const payload = {
    schemaVersion: 1,
    exportedAt: new Date().toISOString(),
    quests: quests.value,
    activityDraft: activityDraft.value,
    userTemplates: userTemplates.value,
  };
  const blob = new Blob([JSON.stringify(payload, null, 2)], { type: 'application/json' });
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement('a');
  anchor.href = url;
  anchor.download = 'discord-quest-studio-backup.json';
  anchor.click();
  URL.revokeObjectURL(url);
}


async function importLocalData(event: Event) {
  const input = event.target as HTMLInputElement;
  const file = input.files?.[0];
  if (!file) return;
  try {
    const payload = JSON.parse(await file.text()) as {
      schemaVersion?: number;
      quests?: QuestRecord[];
      activityDraft?: Partial<MobileActivityConfig>;
      userTemplates?: MobileActivityTemplate[];
    };
    if (payload.schemaVersion !== 1 || !Array.isArray(payload.quests) || !Array.isArray(payload.userTemplates)) {
      throw new Error('This is not a supported Quest Studio backup.');
    }
    if (!window.confirm('Replace the current local quests and templates with this backup?')) return;
    quests.value = payload.quests.filter((item) => item && typeof item.id === 'string' && typeof item.title === 'string');
    userTemplates.value = payload.userTemplates.filter((item) => item && typeof item.id === 'string' && item.config);
    if (payload.activityDraft) {
      activityDraft.value = {
        ...DEFAULT_MOBILE_ACTIVITY,
        ...payload.activityDraft,
        buttons: Array.isArray(payload.activityDraft.buttons) ? payload.activityDraft.buttons : [],
      };
    }
    window.alert('Backup imported successfully.');
  } catch (error) {
    window.alert(error instanceof Error ? error.message : String(error));
  } finally {
    input.value = '';
  }
}

function applyTemplate(template: MobileActivityTemplate) {
  activityDraft.value = cloneMobileActivity(template.config);
}

function saveActivityTemplate() {
  const name = templateName.value.trim();
  if (!name) return;
  userTemplates.value.unshift({
    id: `user-${nanoid(10)}`,
    name,
    description: templateDescription.value.trim() || 'Saved from Android Activity Studio.',
    category: 'custom',
    builtIn: false,
    config: cloneMobileActivity(activityDraft.value),
  });
  templateName.value = '';
  templateDescription.value = '';
}

function duplicateActivityTemplate(template: MobileActivityTemplate) {
  userTemplates.value.unshift({
    id: `user-${nanoid(10)}`,
    name: `${template.name} (Copy)`,
    description: template.description,
    category: 'custom',
    builtIn: false,
    config: cloneMobileActivity(template.config),
  });
}

function deleteActivityTemplate(template: MobileActivityTemplate) {
  if (template.builtIn || !window.confirm(`Delete "${template.name}"?`)) return;
  userTemplates.value = userTemplates.value.filter((item) => item.id !== template.id);
}


async function refreshPresenceStatus() {
  try {
    presenceStatus.value = await invoke<typeof presenceStatus.value>('plugin:discord-presence|get_discord_presence_status');
  } catch (error) {
    presenceStatus.value = {
      available: false,
      initialized: false,
      published: false,
      message: error instanceof Error ? error.message : String(error),
    };
  }
}

function normalizeApplicationIdInput(event: Event) {
  const input = event.target as HTMLInputElement;
  const normalized = normalizeDiscordApplicationId(input.value);
  if (input.value !== normalized) input.value = normalized;
  activityDraft.value.appId = normalized;
}

async function publishActivity() {
  activityValidationAttempted.value = true;
  activityDraft.value.appId = normalizeDiscordApplicationId(activityDraft.value.appId);
  if (activityValidationError.value) {
    presenceError.value = '';
    return;
  }
  presenceBusy.value = true;
  presenceError.value = '';
  try {
    await invoke('plugin:discord-presence|initialize_discord_presence', {
      applicationId: activityDraft.value.appId,
    });
    await invoke('plugin:discord-presence|update_discord_presence', {
      activityJson: JSON.stringify(activityDraft.value),
    });
    presenceStatus.value = {
      available: true,
      initialized: true,
      published: true,
      message: 'Discord confirmed the Rich Presence update.',
    };
  } catch (error) {
    presenceError.value = error instanceof Error ? error.message : String(error);
    await refreshPresenceStatus();
  } finally {
    presenceBusy.value = false;
  }
}

async function clearActivity() {
  presenceBusy.value = true;
  presenceError.value = '';
  try {
    await invoke('plugin:discord-presence|clear_discord_presence');
    presenceStatus.value = {
      ...presenceStatus.value,
      published: false,
      message: 'Rich Presence cleared.',
    };
  } catch (error) {
    presenceError.value = error instanceof Error ? error.message : String(error);
  } finally {
    presenceBusy.value = false;
  }
}

async function loadPlatformInfo() {
  try {
    const info = await invoke<{ platform: string }>('get_platform_info');
    platformLabel.value = info.platform;
  } catch {
    platformLabel.value = 'Android';
  }
}

async function loadStorageInfo() {
  try {
    const info = await invoke<{ games_dir: string }>('get_storage_info');
    storageLabel.value = info.games_dir;
  } catch {
    storageLabel.value = 'Unavailable';
  }
}

onMounted(() => {
  void loadCatalog();
  void loadInstalledApps();
  void refreshPresenceStatus();
  void loadPlatformInfo();
  void loadStorageInfo();
});
</script>

<template>
  <div class="mobile-shell min-h-dvh bg-background text-foreground">
    <header class="sticky top-0 z-20 border-b border-border/80 bg-background/95 px-5 pb-4 pt-[max(env(safe-area-inset-top),1rem)] backdrop-blur">
      <div class="mx-auto flex w-full max-w-xl items-center justify-between">
        <div class="flex items-center gap-3">
          <img src="/logo.png" alt="" class="size-10 rounded-xl object-cover ring-1 ring-border" />
          <div>
            <p class="text-[11px] font-semibold uppercase tracking-[0.2em] text-primary">Discord companion</p>
            <h1 class="text-lg font-bold tracking-tight">Quest Studio</h1>
          </div>
        </div>
        <span class="rounded-full border border-border bg-card px-3 py-1 text-[11px] font-medium text-muted-foreground">Android</span>
      </div>
    </header>

    <main class="mx-auto w-full max-w-xl px-5 pb-28 pt-5">
      <section v-if="activeTab === 'home'" class="space-y-5">
        <div class="space-y-2">
          <p class="text-sm text-muted-foreground">Your Discord gaming companion</p>
          <h2 class="text-3xl font-bold leading-tight tracking-tight">Everything for your next quest.</h2>
          <p class="max-w-md text-sm leading-6 text-muted-foreground">Keep your quest notes, browse the verified game catalog, and prepare your activity profile from Android.</p>
        </div>

        <div class="grid grid-cols-2 gap-3">
          <button class="rounded-2xl border border-border bg-card p-4 text-left transition active:scale-[0.98]" @click="activeTab = 'quests'">
            <TrophyIcon class="mb-4 size-5 text-primary" />
            <p class="text-2xl font-bold tabular-nums">{{ activeQuests.length }}</p>
            <p class="mt-1 text-xs text-muted-foreground">Active quest records</p>
          </button>
          <button class="rounded-2xl border border-border bg-card p-4 text-left transition active:scale-[0.98]" @click="activeTab = 'games'">
            <Gamepad2Icon class="mb-4 size-5 text-primary" />
            <p class="text-2xl font-bold tabular-nums">{{ catalogCount.toLocaleString() }}</p>
            <p class="mt-1 text-xs text-muted-foreground">Catalog entries cached</p>
          </button>
        </div>

        <div class="rounded-2xl border border-border bg-card p-4">
          <div class="flex items-center justify-between gap-3">
            <div>
              <p class="font-semibold">Discord Rich Presence</p>
              <p class="mt-1 text-xs text-muted-foreground">Android native integration status</p>
            </div>
            <span class="rounded-full bg-amber-500/10 px-2.5 py-1 text-[10px] font-semibold text-amber-600">Not connected</span>
          </div>
          <p class="mt-3 text-sm leading-6 text-muted-foreground">The Android UI and saved activity draft are available. Publishing is kept disabled until the official Discord Social SDK RPC adapter is configured and verified on a device.</p>
          <button class="mt-3 inline-flex items-center gap-2 text-sm font-semibold text-primary" @click="activeTab = 'activity'">
            Open Activity Studio <span aria-hidden="true">→</span>
          </button>
        </div>

        <div class="rounded-2xl border border-border bg-card p-4">
          <div class="flex items-center gap-3">
            <div class="grid size-10 place-items-center rounded-xl bg-muted"><ClockIcon class="size-5" /></div>
            <div>
              <p class="font-semibold">Locally recorded time</p>
              <p class="text-xs text-muted-foreground">Manual notes only · not Discord-verified progress</p>
            </div>
          </div>
          <p class="mt-4 text-3xl font-bold tabular-nums">{{ Math.floor(totalRecordedMinutes / 60) }}h {{ totalRecordedMinutes % 60 }}m</p>
        </div>
      </section>

      <section v-else-if="activeTab === 'quests'" class="space-y-5">
        <div class="rounded-2xl border border-primary/30 bg-primary/5 p-4">
          <div class="flex items-start justify-between gap-3">
            <div>
              <p class="text-xs font-semibold uppercase tracking-[0.16em] text-primary">Official mobile flow</p>
              <h3 class="mt-1 text-lg font-bold">Complete eligible Quests in Discord</h3>
            </div>
            <span class="rounded-full border border-primary/20 px-2.5 py-1 text-[10px] font-semibold text-primary">Phone only</span>
          </div>
          <p class="mt-2 text-sm leading-6 text-muted-foreground">Discord controls acceptance, verified progress, and rewards. Quest Studio cannot mark a Quest complete or read private Quest progress. Mobile Quest support is in beta and only works for selected Quest cards.</p>
          <button class="mt-3 w-full rounded-xl bg-primary px-4 py-3 text-sm font-semibold text-primary-foreground disabled:opacity-50" :disabled="!discordAppInstalled" @click="openDiscordForQuests">
            {{ discordAppInstalled ? 'Open Discord Quests' : 'Discord app not detected' }}
          </button>
          <p v-if="!discordAppInstalled" class="mt-2 text-xs text-muted-foreground">Install the official Discord Android app and refresh the Games tab before trying again.</p>
          <p v-if="questGuideError" class="mt-2 rounded-lg border border-destructive/30 p-2 text-xs text-destructive">{{ questGuideError }}</p>
          <p class="mt-2 text-xs text-muted-foreground">In Discord, open You → Quests, accept a Quest that is available on mobile, then complete its displayed instructions. You can claim eligible rewards from Quest Home.</p>
        </div>

        <div class="space-y-3 rounded-2xl border border-border bg-card p-4">
          <div>
            <p class="text-xs font-semibold uppercase tracking-[0.16em] text-primary">Mobile compatibility</p>
            <h3 class="mt-1 font-semibold">Which Quests can work without a computer?</h3>
          </div>
          <div class="space-y-3 text-sm">
            <div class="rounded-xl border border-border p-3">
              <div class="flex items-center justify-between gap-2"><p class="font-semibold">Selected mobile Quests</p><span class="text-[10px] font-semibold text-emerald-600">Supported by Discord Beta</span></div>
              <p class="mt-1 text-xs leading-5 text-muted-foreground">Accept and track these only when the Quest is visible in the Discord mobile Quest tab and its card provides the mobile flow.</p>
            </div>
            <div class="rounded-xl border border-border p-3">
              <div class="flex items-center justify-between gap-2"><p class="font-semibold">Publisher-verified game actions</p><span class="text-[10px] font-semibold text-amber-600">Quest-dependent</span></div>
              <p class="mt-1 text-xs leading-5 text-muted-foreground">May work with a supported mobile game when the Quest asks for a specific in-game action and the publisher links your account and reports completion. Sync can take up to 36 hours.</p>
            </div>
            <div class="rounded-xl border border-border p-3">
              <div class="flex items-center justify-between gap-2"><p class="font-semibold">Playtime, streaming, and Cloud Play</p><span class="text-[10px] font-semibold text-destructive">Desktop required</span></div>
              <p class="mt-1 text-xs leading-5 text-muted-foreground">Discord's current instructions require the desktop app to track playtime, stream a game, or complete Cloud Play Quests. This app cannot replace that verification.</p>
            </div>
            <div class="rounded-xl border border-border p-3">
              <div class="flex items-center justify-between gap-2"><p class="font-semibold">Video Quests</p><span class="text-[10px] font-semibold text-amber-600">Check Quest card</span></div>
              <p class="mt-1 text-xs leading-5 text-muted-foreground">Discord documents watching in its desktop app or browser client. Do not assume the mobile app supports a particular Video Quest unless Discord shows that option on its Quest card.</p>
            </div>
          </div>
          <p class="text-[11px] leading-4 text-muted-foreground">Compatibility follows Discord's published Quest FAQ. Availability can vary by Quest, account, region, and experiment eligibility.</p>
        </div>

        <div class="flex items-end justify-between gap-3">
          <div>
            <p class="text-xs font-semibold uppercase tracking-[0.18em] text-primary">Quest tracker</p>
            <h2 class="mt-1 text-2xl font-bold">My Quests</h2>
          </div>
          <button class="inline-flex items-center gap-2 rounded-xl bg-primary px-3 py-2 text-sm font-semibold text-primary-foreground" @click="questFormOpen = !questFormOpen">
            <PlusIcon class="size-4" /> Add quest
          </button>
        </div>

        <form v-if="questFormOpen" class="space-y-3 rounded-2xl border border-border bg-card p-4" @submit.prevent="createQuest">
          <label class="block space-y-1.5">
            <span class="text-xs font-medium text-muted-foreground">Quest name *</span>
            <input v-model="questTitle" required maxlength="100" placeholder="e.g. Play for 15 minutes" class="w-full rounded-xl border border-border bg-background px-3 py-3 text-sm outline-none focus:border-primary" />
          </label>
          <label class="block space-y-1.5">
            <span class="text-xs font-medium text-muted-foreground">Game or campaign</span>
            <input v-model="questGame" maxlength="100" placeholder="Game name" class="w-full rounded-xl border border-border bg-background px-3 py-3 text-sm outline-none focus:border-primary" />
          </label>
          <div class="grid grid-cols-2 gap-3">
            <label class="block space-y-1.5">
              <span class="text-xs font-medium text-muted-foreground">Quest type</span>
              <select v-model="questType" class="w-full rounded-xl border border-border bg-background px-3 py-3 text-sm">
                <option>Play</option><option>Stream</option><option>Video</option><option>Game Action</option><option>Other</option>
              </select>
            </label>
            <label class="block space-y-1.5">
              <span class="text-xs font-medium text-muted-foreground">Required minutes</span>
              <input v-model.number="questRequiredMinutes" type="number" min="0" max="100000" class="w-full rounded-xl border border-border bg-background px-3 py-3 text-sm" />
            </label>
          </div>
          <label class="block space-y-1.5">
            <span class="text-xs font-medium text-muted-foreground">Expiration date</span>
            <input v-model="questExpiresAt" type="date" class="w-full rounded-xl border border-border bg-background px-3 py-3 text-sm" />
          </label>
          <label class="block space-y-1.5">
            <span class="text-xs font-medium text-muted-foreground">Notes</span>
            <textarea v-model="questNotes" rows="2" maxlength="1000" placeholder="Requirements, reward, or reminders..." class="w-full resize-y rounded-xl border border-border bg-background px-3 py-3 text-sm" />
          </label>
          <div class="flex gap-2">
            <button type="submit" class="flex-1 rounded-xl bg-primary px-4 py-3 text-sm font-semibold text-primary-foreground">{{ editingQuestId ? "Update quest" : "Save quest" }}</button>
            <button type="button" class="rounded-xl border border-border px-4 py-3 text-sm" @click="resetQuestForm">Cancel</button>
          </div>
        </form>

        <div v-if="activeQuests.length === 0" class="rounded-2xl border border-dashed border-border px-5 py-10 text-center">
          <TrophyIcon class="mx-auto size-8 text-muted-foreground" />
          <p class="mt-3 font-semibold">No quest records yet</p>
          <p class="mt-1 text-sm text-muted-foreground">Add a quest to keep its requirements and your notes in one place.</p>
        </div>

        <article v-for="quest in activeQuests" :key="quest.id" class="space-y-3 rounded-2xl border border-border bg-card p-4">
          <div class="flex items-start justify-between gap-3">
            <div class="min-w-0">
              <p class="font-semibold">{{ quest.title }}</p>
              <p class="mt-1 text-xs text-muted-foreground">{{ quest.game || 'No game specified' }} · {{ quest.type }}</p>
            </div>
            <button class="rounded-lg p-2 text-muted-foreground hover:bg-muted" aria-label="Delete quest" @click="removeQuest(quest)"><Trash2Icon class="size-4" /></button>
          </div>
          <div class="flex items-center justify-between text-xs text-muted-foreground">
            <span>{{ quest.recordedMinutes }} / {{ quest.requiredMinutes }} minutes locally recorded</span>
            <span v-if="quest.expiresAt">Expires {{ quest.expiresAt }}</span>
          </div>
          <div class="h-2 overflow-hidden rounded-full bg-muted">
            <div class="h-full rounded-full bg-primary transition-all" :style="{ width: `${quest.requiredMinutes > 0 ? Math.min(100, quest.recordedMinutes / quest.requiredMinutes * 100) : 0}%` }" />
          </div>
          <p v-if="quest.notes" class="whitespace-pre-wrap text-xs leading-5 text-muted-foreground">{{ quest.notes }}</p>
          <div class="flex flex-wrap gap-2">
            <button class="rounded-lg border border-border px-3 py-2 text-xs font-semibold" @click="recordMinutes(quest, 5)">+5 min</button>
            <button class="rounded-lg border border-border px-3 py-2 text-xs font-semibold" @click="recordMinutes(quest, 15)">+15 min</button>
            <button class="rounded-lg border border-border px-3 py-2 text-xs font-semibold" @click="editQuest(quest)">Edit</button>
            <button class="rounded-lg border border-border px-3 py-2 text-xs font-semibold" @click="quest.claimed = true">Archive</button>
          </div>
          <p class="text-[11px] leading-4 text-amber-600">Local record only. Discord remains the source of truth for Quest progress and rewards.</p>
        </article>

        <div v-if="claimedQuests.length" class="pt-2">
          <p class="mb-2 text-xs font-semibold uppercase tracking-wider text-muted-foreground">Archived ({{ claimedQuests.length }})</p>
          <div v-for="quest in claimedQuests" :key="quest.id" class="mb-2 flex items-center justify-between rounded-xl border border-border px-3 py-3 text-sm">
            <span class="truncate text-muted-foreground">{{ quest.title }}</span>
            <button class="text-xs font-semibold text-primary" @click="quest.claimed = false">Restore</button>
          </div>
        </div>
      </section>

      <section v-else-if="activeTab === 'games'" class="space-y-5">
        <div>
          <p class="text-xs font-semibold uppercase tracking-[0.18em] text-primary">Android applications</p>
          <h2 class="mt-1 text-2xl font-bold">Game Catalog</h2>
          <p class="mt-1 text-sm text-muted-foreground">{{ installedApps.length }} launchable apps on this device</p>
        </div>
        <div class="space-y-3 rounded-2xl border border-border bg-card p-4">
          <div class="flex items-center justify-between gap-3">
            <div><p class="font-semibold">Installed Android apps</p><p class="text-xs text-muted-foreground">Discovered through Android PackageManager</p></div>
            <button class="rounded-lg border border-border px-3 py-2 text-xs font-semibold" :disabled="installedAppsBusy" @click="loadInstalledApps"><RefreshCwIcon class="mr-1 inline size-3" :class="{ 'animate-spin': installedAppsBusy }" />Refresh</button>
          </div>
          <p v-if="installedAppsError" class="rounded-lg border border-destructive/30 p-3 text-xs text-destructive">{{ installedAppsError }}</p>
          <div v-if="installedAppsBusy && !installedApps.length" class="py-5 text-center text-xs text-muted-foreground">Scanning installed applications…</div>
          <div v-else-if="installedApps.length" class="max-h-80 space-y-2 overflow-y-auto">
            <div v-for="app in installedApps" :key="app.packageName" class="flex items-center justify-between gap-3 rounded-xl border border-border p-3">
              <div class="min-w-0"><p class="truncate text-sm font-semibold">{{ app.appName }}</p><p class="mt-1 truncate font-mono text-[10px] text-muted-foreground">{{ app.packageName }}</p></div>
              <button class="shrink-0 rounded-lg bg-primary px-3 py-2 text-xs font-semibold text-primary-foreground" @click="launchInstalledApp(app)">Open</button>
            </div>
          </div>
          <p v-else class="py-3 text-center text-xs text-muted-foreground">No launchable applications were found on this device.</p>
        </div>
        <div class="space-y-2">
          <p class="text-xs font-semibold uppercase tracking-[0.18em] text-primary">Discord verified game catalog</p>
          <p class="text-sm text-muted-foreground">{{ catalogCount.toLocaleString() }} catalog entries · source: {{ catalogSource }}</p>
        </div>
        <form class="flex gap-2" @submit.prevent="searchCatalog">
          <div class="relative min-w-0 flex-1">
            <SearchIcon class="absolute left-3 top-1/2 size-4 -translate-y-1/2 text-muted-foreground" />
            <input v-model="catalogQuery" placeholder="Search games..." class="w-full rounded-xl border border-border bg-card py-3 pl-10 pr-3 text-sm outline-none focus:border-primary" />
          </div>
          <button class="rounded-xl bg-primary px-4 text-sm font-semibold text-primary-foreground" :disabled="catalogBusy">Search</button>
        </form>
        <button class="inline-flex items-center gap-2 text-xs font-semibold text-primary" :disabled="catalogBusy" @click="refreshCatalog">
          <RefreshCwIcon class="size-3.5" :class="{ 'animate-spin': catalogBusy }" /> Refresh catalog
        </button>
        <p v-if="catalogError" class="rounded-xl border border-destructive/30 bg-destructive/5 p-3 text-sm text-destructive">{{ catalogError }}</p>
        <div v-if="catalogResults.length" class="space-y-2">
          <article v-for="game in catalogResults" :key="game.id" class="rounded-xl border border-border bg-card p-3">
            <div class="flex items-center justify-between gap-3">
              <div class="min-w-0">
                <p class="truncate text-sm font-semibold">{{ game.name }}</p>
                <p class="mt-1 text-[11px] text-muted-foreground">Application ID: {{ game.id }}</p>
              </div>
              <span class="shrink-0 rounded-lg bg-muted px-2 py-1 text-[10px] text-muted-foreground">{{ game.executables?.length || 0 }} executables</span>
            </div>
            <p v-if="game.aliases?.length" class="mt-2 text-xs text-muted-foreground">Aliases: {{ game.aliases.slice(0, 4).join(', ') }}</p>
            <div v-if="game.executables?.length" class="mt-2 flex flex-wrap gap-1.5">
              <span v-for="exe in game.executables.slice(0, 4)" :key="exe.name" class="rounded-md border border-border px-2 py-1 font-mono text-[10px] text-muted-foreground">{{ exe.os || 'unknown' }}</span>
            </div>
          </article>
        </div>
        <div v-else class="rounded-2xl border border-dashed border-border p-6 text-center text-sm text-muted-foreground">
          Search the catalog to inspect registered games. Desktop executables are informational here; they are not Android launch targets.
        </div>
      </section>

      <section v-else-if="activeTab === 'activity'" class="space-y-5">
        <div>
          <p class="text-xs font-semibold uppercase tracking-[0.18em] text-primary">Activity studio</p>
          <h2 class="mt-1 text-2xl font-bold">Rich Presence</h2>
          <p class="mt-1 text-sm text-muted-foreground">Build, preview, and save full activity configurations.</p>
        </div>
        <div class="rounded-2xl border border-border bg-card p-4">
          <div class="flex items-center justify-between gap-3">
            <div>
              <p class="text-sm font-semibold">Discord Social SDK</p>
              <p class="mt-1 text-xs text-muted-foreground">{{ presenceStatus.message }}</p>
            </div>
            <span class="rounded-full px-2.5 py-1 text-[10px] font-semibold" :class="presenceStatus.published ? 'bg-emerald-500/10 text-emerald-600' : presenceStatus.available ? 'bg-sky-500/10 text-sky-600' : 'bg-amber-500/10 text-amber-600'">{{ presenceStatus.published ? 'Published' : presenceStatus.available ? 'Available' : 'Not configured' }}</span>
          </div>
          <p class="mt-3 text-xs leading-5 text-muted-foreground">Publishing requires your own Discord Application ID with Social SDK enabled, the official discord_partner_sdk.aar, and Discord Android installed and signed in. Without these prerequisites the app refuses to report a successful update.</p>
          <p class="mt-2 text-xs leading-5 text-amber-600">Rich Presence only changes the activity shown on your Discord profile. It does not accept, track, complete, or claim Discord Quests.</p>
          <p v-if="presenceError" class="mt-3 rounded-lg border border-destructive/30 bg-destructive/5 p-3 text-xs text-destructive">{{ presenceError }}</p>
          <div class="mt-3 flex gap-2">
            <button class="flex-1 rounded-xl bg-primary px-4 py-3 text-sm font-semibold text-primary-foreground disabled:opacity-50" :disabled="presenceBusy" @click="publishActivity">{{ presenceBusy ? 'Working…' : 'Publish to Discord' }}</button>
            <button class="rounded-xl border border-border px-4 py-3 text-sm font-semibold disabled:opacity-50" :disabled="presenceBusy || !presenceStatus.published" @click="clearActivity">Clear</button>
          </div>
        </div>

        <div class="space-y-3 rounded-2xl border border-border bg-card p-4">
          <div class="flex items-center justify-between">
            <div><p class="font-semibold">Activity templates</p><p class="text-xs text-muted-foreground">{{ BUILT_IN_MOBILE_TEMPLATES.length }} built-in · {{ userTemplates.length }} saved</p></div>
          </div>
          <div class="grid grid-cols-2 gap-2">
            <button v-for="template in allTemplates" :key="template.id" class="rounded-xl border border-border bg-background p-3 text-left transition active:scale-[0.98]" @click="applyTemplate(template)">
              <span class="block text-[10px] font-semibold uppercase tracking-wider text-primary">{{ template.category }}</span>
              <span class="mt-1 block text-sm font-semibold">{{ template.name }}</span>
              <span class="mt-1 block text-[11px] leading-4 text-muted-foreground">{{ template.description }}</span>
              <span class="mt-2 block text-[10px] text-muted-foreground">{{ template.builtIn ? 'Built-in' : 'Custom' }}</span>
            </button>
          </div>
          <div class="space-y-2 border-t border-border pt-3">
            <p class="text-xs font-semibold uppercase tracking-wider text-muted-foreground">Save current draft</p>
            <input v-model="templateName" maxlength="60" placeholder="Template name" class="w-full rounded-xl border border-border bg-background px-3 py-3 text-sm" />
            <input v-model="templateDescription" maxlength="160" placeholder="Description (optional)" class="w-full rounded-xl border border-border bg-background px-3 py-3 text-sm" />
            <button class="w-full rounded-xl bg-primary px-4 py-3 text-sm font-semibold text-primary-foreground disabled:opacity-50" :disabled="!templateName.trim()" @click="saveActivityTemplate">Save template</button>
          </div>
          <div v-if="userTemplates.length" class="space-y-2 border-t border-border pt-3">
            <p class="text-xs font-semibold uppercase tracking-wider text-muted-foreground">Manage saved templates</p>
            <div v-for="template in userTemplates" :key="template.id" class="flex items-center justify-between gap-2 rounded-xl border border-border p-3">
              <button class="min-w-0 flex-1 text-left" @click="applyTemplate(template)"><span class="block truncate text-sm font-semibold">{{ template.name }}</span><span class="block truncate text-xs text-muted-foreground">{{ template.description }}</span></button>
              <button class="rounded-lg border border-border px-2.5 py-2 text-xs" @click="duplicateActivityTemplate(template)">Copy</button>
              <button class="rounded-lg border border-border px-2.5 py-2 text-xs text-destructive" @click="deleteActivityTemplate(template)">Delete</button>
            </div>
          </div>
        </div>

        <div class="space-y-3 rounded-2xl border border-border bg-card p-4">
          <p class="font-semibold">General</p>
          <label class="block space-y-1.5"><span class="text-xs font-medium text-muted-foreground">Discord Application ID</span><input :value="activityDraft.appId" @input="normalizeApplicationIdInput" inputmode="numeric" maxlength="22" placeholder="15–22 digit Application ID" class="w-full rounded-xl border border-border bg-background px-3 py-3 text-sm" /></label>
          <label class="block space-y-1.5"><span class="text-xs font-medium text-muted-foreground">Application name</span><input v-model="activityDraft.displayName" maxlength="128" placeholder="Game or application name" class="w-full rounded-xl border border-border bg-background px-3 py-3 text-sm" /></label>
          <label class="block space-y-1.5"><span class="text-xs font-medium text-muted-foreground">Activity type</span><select v-model.number="activityDraft.activityKind" class="w-full rounded-xl border border-border bg-background px-3 py-3 text-sm"><option :value="0">Playing</option><option :value="2">Listening</option><option :value="3">Watching</option><option :value="5">Competing</option></select></label>
          <label class="block space-y-1.5"><span class="text-xs font-medium text-muted-foreground">Details</span><input v-model="activityDraft.details" maxlength="128" placeholder="What are you doing?" class="w-full rounded-xl border border-border bg-background px-3 py-3 text-sm" /></label>
          <label class="block space-y-1.5"><span class="text-xs font-medium text-muted-foreground">State</span><input v-model="activityDraft.state" maxlength="128" placeholder="Additional status" class="w-full rounded-xl border border-border bg-background px-3 py-3 text-sm" /></label>
        </div>

        <div class="space-y-3 rounded-2xl border border-border bg-card p-4">
          <p class="font-semibold">Assets</p>
          <label class="block space-y-1.5"><span class="text-xs font-medium text-muted-foreground">Large image HTTPS URL</span><input v-model="activityDraft.largeImageKey" type="url" placeholder="https://example.com/large.png" class="w-full rounded-xl border border-border bg-background px-3 py-3 text-sm" /></label>
          <label class="block space-y-1.5"><span class="text-xs font-medium text-muted-foreground">Large image tooltip</span><input v-model="activityDraft.largeImageText" maxlength="128" placeholder="Large image description" class="w-full rounded-xl border border-border bg-background px-3 py-3 text-sm" /></label>
          <label class="block space-y-1.5"><span class="text-xs font-medium text-muted-foreground">Small image HTTPS URL</span><input v-model="activityDraft.smallImageKey" type="url" placeholder="https://example.com/small.png" class="w-full rounded-xl border border-border bg-background px-3 py-3 text-sm" /></label>
          <label class="block space-y-1.5"><span class="text-xs font-medium text-muted-foreground">Small image tooltip</span><input v-model="activityDraft.smallImageText" maxlength="128" placeholder="Small image description" class="w-full rounded-xl border border-border bg-background px-3 py-3 text-sm" /></label>
        </div>

        <div class="space-y-3 rounded-2xl border border-border bg-card p-4">
          <p class="font-semibold">Timestamps</p>
          <select v-model="activityDraft.timestampMode" class="w-full rounded-xl border border-border bg-background px-3 py-3 text-sm"><option value="none">No timestamp</option><option value="elapsed_now">Elapsed from now</option><option value="elapsed_offset">Elapsed with offset</option><option value="countdown">Countdown</option></select>
          <div v-if="activityDraft.timestampMode === 'elapsed_offset'" class="grid grid-cols-2 gap-2">
            <label class="space-y-1.5"><span class="text-xs text-muted-foreground">Hours</span><input v-model.number="activityDraft.elapsedHours" type="number" min="0" max="999" class="w-full rounded-xl border border-border bg-background px-3 py-3 text-sm" /></label>
            <label class="space-y-1.5"><span class="text-xs text-muted-foreground">Minutes</span><input v-model.number="activityDraft.elapsedMinutes" type="number" min="0" max="59" class="w-full rounded-xl border border-border bg-background px-3 py-3 text-sm" /></label>
          </div>
          <label v-if="activityDraft.timestampMode === 'countdown'" class="block space-y-1.5"><span class="text-xs text-muted-foreground">Countdown minutes</span><input v-model.number="activityDraft.countdownMinutes" type="number" min="1" max="10080" class="w-full rounded-xl border border-border bg-background px-3 py-3 text-sm" /></label>
        </div>

        <div class="space-y-3 rounded-2xl border border-border bg-card p-4">
          <div class="flex items-center justify-between gap-2"><p class="font-semibold">Party information</p><input v-model="activityDraft.partyEnabled" type="checkbox" class="size-5 accent-primary" aria-label="Enable party information" /></div>
          <template v-if="activityDraft.partyEnabled">
            <label class="block space-y-1.5"><span class="text-xs text-muted-foreground">Party ID</span><input v-model="activityDraft.partyId" maxlength="128" placeholder="Party identifier" class="w-full rounded-xl border border-border bg-background px-3 py-3 text-sm" /></label>
            <div class="grid grid-cols-2 gap-2">
              <label class="space-y-1.5"><span class="text-xs text-muted-foreground">Party size</span><input v-model.number="activityDraft.partySize" type="number" min="1" max="100" class="w-full rounded-xl border border-border bg-background px-3 py-3 text-sm" /></label>
              <label class="space-y-1.5"><span class="text-xs text-muted-foreground">Maximum</span><input v-model.number="activityDraft.partyMax" type="number" min="1" max="100" class="w-full rounded-xl border border-border bg-background px-3 py-3 text-sm" /></label>
            </div>
            <label class="block space-y-1.5">
              <span class="text-xs text-muted-foreground">Party privacy</span>
              <select v-model.number="activityDraft.partyPrivacy" class="w-full rounded-xl border border-border bg-background px-3 py-3 text-sm">
                <option :value="0">Private (request to join)</option>
                <option :value="1">Public (joinable, subject to account settings)</option>
              </select>
            </label>
          </template>
        </div>

        <div class="space-y-3 rounded-2xl border border-border bg-card p-4">
          <p class="font-semibold">Activity buttons</p>
          <div v-for="(button, index) in activityDraft.buttons" :key="index" class="space-y-2 rounded-xl border border-border p-3">
            <input v-model="button.label" maxlength="32" placeholder="Button label" class="w-full rounded-xl border border-border bg-background px-3 py-3 text-sm" />
            <input v-model="button.url" type="url" placeholder="https://example.com" class="w-full rounded-xl border border-border bg-background px-3 py-3 text-sm" />
            <button class="text-xs font-semibold text-destructive" @click="activityDraft.buttons.splice(index, 1)">Remove button</button>
          </div>
          <button v-if="activityDraft.buttons.length < 2" class="w-full rounded-xl border border-border px-4 py-3 text-sm font-semibold" @click="activityDraft.buttons.push({ label: '', url: '' })">Add activity button</button>
        </div>

        <p v-if="activityValidationAttempted && activityValidationError" class="rounded-xl border border-destructive/30 bg-destructive/5 p-3 text-sm text-destructive">{{ activityValidationError }}</p>
        <p v-else-if="activityValidationError" class="rounded-xl border border-border bg-muted/30 p-3 text-xs text-muted-foreground">Add your Discord Application ID (15–22 digits) and complete the required fields before publishing.</p>
        <div class="rounded-2xl border border-border bg-card p-4">
          <p class="text-xs font-semibold uppercase tracking-wider text-muted-foreground">Local preview · Draft only</p>
          <p class="mt-3 text-sm font-semibold">{{ activityDraft.displayName || 'Your application name' }}</p>
          <p class="mt-1 text-sm">{{ activityDraft.details || 'Activity details' }}</p>
          <p class="mt-1 text-xs text-muted-foreground">{{ activityDraft.state || 'Activity state' }}</p>
          <div v-if="activityDraft.buttons.length" class="mt-3 flex flex-wrap gap-2"><span v-for="button in activityDraft.buttons" :key="button.label" class="rounded-md border border-border px-2 py-1 text-[10px]">{{ button.label || 'Button' }}</span></div>
        </div>
      </section>

      <section v-else class="space-y-5">
        <div>
          <p class="text-xs font-semibold uppercase tracking-[0.18em] text-primary">Preferences</p>
          <h2 class="mt-1 text-2xl font-bold">Settings</h2>
        </div>
        <div class="divide-y divide-border rounded-2xl border border-border bg-card px-4">
          <div class="flex items-center justify-between py-4">
            <div><p class="text-sm font-semibold">Platform</p><p class="text-xs text-muted-foreground">Runtime environment</p></div>
            <span class="text-xs text-muted-foreground">{{ platformLabel }}</span>
          </div>
          <div class="py-4">
            <p class="text-sm font-semibold">Local storage</p>
            <p class="mt-1 break-all text-xs text-muted-foreground">{{ storageLabel }}</p>
          </div>
          <div class="flex items-center justify-between gap-3 py-4">
            <div><p class="text-sm font-semibold">Game catalog</p><p class="text-xs text-muted-foreground">Clear cached catalog data</p></div>
            <button class="rounded-lg border border-border px-3 py-2 text-xs font-semibold" @click="invoke('clear_gamelist_cache').then(() => { catalogCount = 0; catalogSource = 'Cleared'; catalogResults = []; }).catch((error) => { catalogError = String(error); })">Clear cache</button>
          </div>
        </div>
        <div class="grid grid-cols-2 gap-2">
          <button class="rounded-xl border border-border bg-card px-4 py-3 text-sm font-semibold" @click="exportLocalData">Export backup</button>
          <label class="rounded-xl border border-border bg-card px-4 py-3 text-center text-sm font-semibold">Import backup<input class="hidden" type="file" accept="application/json,.json" @change="importLocalData" /></label>
        </div>
        <div class="rounded-2xl border border-border bg-card p-4">
          <p class="text-sm font-semibold">Desktop Companion</p>
          <p class="mt-1 text-xs leading-5 text-muted-foreground">Secure QR pairing and remote desktop game control are planned for the next implementation phase. This build does not expose an unauthenticated remote-control service.</p>
        </div>
        <p class="text-center text-[11px] text-muted-foreground">Discord Quest Studio · Android foundation build</p>
      </section>
    </main>

    <nav class="fixed inset-x-0 bottom-0 z-30 border-t border-border bg-background/95 px-2 pb-[max(env(safe-area-inset-bottom),0.5rem)] pt-2 backdrop-blur">
      <div class="mx-auto grid max-w-xl grid-cols-5 gap-1">
        <button v-for="item in navItems" :key="item.id" class="flex flex-col items-center gap-1 rounded-xl px-1 py-2 text-[10px] font-medium transition" :class="activeTab === item.id ? 'bg-primary/10 text-primary' : 'text-muted-foreground'" @click="activeTab = item.id">
          <component :is="item.icon" class="size-5" />
          <span>{{ item.label }}</span>
        </button>
      </div>
    </nav>
  </div>
</template>
