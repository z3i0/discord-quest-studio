import { createGlobalState, useStorage } from '@vueuse/core';
import { nanoid } from 'nanoid';
import { computed, ref } from 'vue';

export const LEGACY_PLAYGROUND_APP_ID = '1361728268088381706';
export const DEFAULT_APP_ID = '1442729602559643668'; // Firefox (clean verified ID from catalog)

export const ActivityKind = {
  Playing: 0,
  Listening: 2,
  Watching: 3,
  Competing: 5,
} as const;

export type ActivityKindValue = (typeof ActivityKind)[keyof typeof ActivityKind];

export const ACTIVITY_KIND_OPTIONS: Array<{
  value: ActivityKindValue;
  label: string;
  prefix: string;
}> = [
  { value: ActivityKind.Playing, label: 'Playing', prefix: 'Playing' },
  { value: ActivityKind.Listening, label: 'Listening', prefix: 'Listening to' },
  { value: ActivityKind.Watching, label: 'Watching', prefix: 'Watching' },
  { value: ActivityKind.Competing, label: 'Competing', prefix: 'Competing in' },
];

export type TimestampMode = 'none' | 'elapsed_now' | 'elapsed_offset' | 'countdown';

export type PartyPrivacyValue = 0 | 1;

export interface CustomActivityButton {
  label: string;
  url: string;
}

export interface CustomActivityConfig {
  appId: string;
  displayName: string;
  activityKind: ActivityKindValue;
  details: string;
  state: string;
  largeImageKey: string;
  largeImageText: string;
  smallImageKey: string;
  smallImageText: string;
  timestampMode: TimestampMode;
  elapsedHours: number;
  elapsedMinutes: number;
  countdownMinutes: number;
  partyEnabled: boolean;
  partyId: string;
  partySize: number;
  partyMax: number;
  partyPrivacy: PartyPrivacyValue;
  buttons: CustomActivityButton[];
  instance: boolean;
}

export type TemplateCategory = 'gaming' | 'coding' | 'media' | 'focus' | 'social' | 'custom';

export interface ActivityTemplate {
  id: string;
  name: string;
  description: string;
  category: TemplateCategory;
  builtIn: boolean;
  config: CustomActivityConfig;
}

export interface CustomActivityRpcStatus {
  connected: boolean;
  app_id: string | null;
  username: string | null;
  accepted_large_image?: string | null;
  accepted_small_image?: string | null;
}

export function createDefaultConfig(): CustomActivityConfig {
  return {
    appId: DEFAULT_APP_ID,
    displayName: 'Firefox',
    activityKind: ActivityKind.Playing,
    details: 'Chilling in Discord',
    state: 'Using Quest Completer',
    largeImageKey: '',
    largeImageText: '',
    smallImageKey: '',
    smallImageText: '',
    timestampMode: 'elapsed_now',
    elapsedHours: 0,
    elapsedMinutes: 30,
    countdownMinutes: 25,
    partyEnabled: false,
    partyId: '',
    partySize: 1,
    partyMax: 4,
    partyPrivacy: 0,
    buttons: [],
    instance: false,
  };
}

export function cloneConfig(config: CustomActivityConfig): CustomActivityConfig {
  return {
    ...config,
    buttons: config.buttons.map((b) => ({ ...b })),
  };
}

export const BUILT_IN_TEMPLATES: ActivityTemplate[] = [
  {
    id: 'builtin-ranked-grind',
    name: 'Ranked Grind',
    description: 'Competitive gaming status with party size and elapsed timer.',
    category: 'gaming',
    builtIn: true,
    config: {
      appId: '700136079562375258',
      displayName: 'VALORANT',
      activityKind: ActivityKind.Playing,
      details: 'Competitive Match — Overtime',
      state: 'In a Squad',
      largeImageKey: '',
      largeImageText: 'Competitive Arena',
      smallImageKey: '',
      smallImageText: 'Online',
      timestampMode: 'elapsed_now',
      elapsedHours: 0,
      elapsedMinutes: 45,
      countdownMinutes: 20,
      partyEnabled: true,
      partyId: 'ranked-squad-01',
      partySize: 3,
      partyMax: 5,
      partyPrivacy: 0,
      buttons: [],
      instance: true,
    },
  },
  {
    id: 'builtin-deep-coding',
    name: 'Deep Coding',
    description: 'Developer presence with custom elapsed time and repo button.',
    category: 'coding',
    builtIn: true,
    config: {
      appId: '1124352333376147466',
      displayName: 'Godot Engine',
      activityKind: ActivityKind.Playing,
      details: 'Editing src/pages/ActivityStudioView.vue',
      state: 'Workspace: discord-quest-completer',
      largeImageKey: '',
      largeImageText: 'TypeScript + Rust',
      smallImageKey: '',
      smallImageText: 'Tauri v2',
      timestampMode: 'elapsed_offset',
      elapsedHours: 1,
      elapsedMinutes: 15,
      countdownMinutes: 30,
      partyEnabled: false,
      partyId: '',
      partySize: 1,
      partyMax: 4,
      partyPrivacy: 0,
      buttons: [
        { label: 'View GitHub', url: 'https://github.com' },
      ],
      instance: false,
    },
  },
  {
    id: 'builtin-movie-night',
    name: 'Movie & Anime Night',
    description: 'Watching status with remaining countdown timer.',
    category: 'media',
    builtIn: true,
    config: {
      appId: DEFAULT_APP_ID,
      displayName: 'Firefox',
      activityKind: ActivityKind.Watching,
      details: 'Episode 12 — Season Finale',
      state: '4K HDR • Watch Party',
      largeImageKey: '',
      largeImageText: 'Now Playing',
      smallImageKey: '',
      smallImageText: 'Playing',
      timestampMode: 'countdown',
      elapsedHours: 0,
      elapsedMinutes: 0,
      countdownMinutes: 42,
      partyEnabled: true,
      partyId: 'watch-party-01',
      partySize: 2,
      partyMax: 6,
      partyPrivacy: 1,
      buttons: [],
      instance: false,
    },
  },
  {
    id: 'builtin-lofi-radio',
    name: 'Lo-Fi Radio',
    description: 'Listening presence for music, podcasts, or chill playlists.',
    category: 'media',
    builtIn: true,
    config: {
      appId: DEFAULT_APP_ID,
      displayName: 'Firefox',
      activityKind: ActivityKind.Listening,
      details: 'Late Night Lo-Fi Radio',
      state: 'Chill Beats to Relax & Code To',
      largeImageKey: '',
      largeImageText: '24/7 Lo-Fi Stream',
      smallImageKey: '',
      smallImageText: 'Listening',
      timestampMode: 'elapsed_now',
      elapsedHours: 0,
      elapsedMinutes: 20,
      countdownMinutes: 30,
      partyEnabled: false,
      partyId: '',
      partySize: 1,
      partyMax: 2,
      partyPrivacy: 0,
      buttons: [],
      instance: false,
    },
  },
  {
    id: 'builtin-pomodoro-focus',
    name: 'Pomodoro Focus',
    description: 'Study or deep work sprint with a 25-minute countdown.',
    category: 'focus',
    builtIn: true,
    config: {
      appId: DEFAULT_APP_ID,
      displayName: 'Firefox',
      activityKind: ActivityKind.Competing,
      details: 'Pomodoro Sprint 2 of 4',
      state: 'Heads Down • Do Not Disturb',
      largeImageKey: '',
      largeImageText: 'Focus Timer',
      smallImageKey: '',
      smallImageText: 'Active',
      timestampMode: 'countdown',
      elapsedHours: 0,
      elapsedMinutes: 0,
      countdownMinutes: 25,
      partyEnabled: false,
      partyId: '',
      partySize: 1,
      partyMax: 1,
      partyPrivacy: 0,
      buttons: [],
      instance: false,
    },
  },
  {
    id: 'builtin-live-stream',
    name: 'Live Broadcast',
    description: 'Creator presence with clickable stream & community links.',
    category: 'social',
    builtIn: true,
    config: {
      appId: DEFAULT_APP_ID,
      displayName: 'Firefox',
      activityKind: ActivityKind.Watching,
      details: 'Live Now — Building Cool Stuff',
      state: 'Chatting with Community',
      largeImageKey: '',
      largeImageText: 'On Air',
      smallImageKey: '',
      smallImageText: 'LIVE',
      timestampMode: 'elapsed_now',
      elapsedHours: 0,
      elapsedMinutes: 0,
      countdownMinutes: 60,
      partyEnabled: false,
      partyId: '',
      partySize: 1,
      partyMax: 10,
      partyPrivacy: 1,
      buttons: [
        { label: 'Watch Stream', url: 'https://twitch.tv' },
        { label: 'Join Community', url: 'https://discord.com' },
      ],
      instance: false,
    },
  },
];

export function getActivityKindPrefix(kind: ActivityKindValue): string {
  return ACTIVITY_KIND_OPTIONS.find((opt) => opt.value === kind)?.prefix ?? 'Playing';
}

export function buildActivityPayload(config: CustomActivityConfig): Record<string, unknown> {
  const nowSec = Math.floor(Date.now() / 1000);
  const payload: Record<string, unknown> = {
    app_id: config.appId.trim(),
    activity_kind: config.activityKind,
    instance: config.instance,
  };

  if (config.details.trim()) {
    payload.details = config.details.trim();
  }
  if (config.state.trim()) {
    payload.state = config.state.trim();
  }

  if (config.largeImageKey.trim()) {
    payload.largeImageKey = config.largeImageKey.trim();
    if (config.largeImageText.trim()) {
      payload.largeImageText = config.largeImageText.trim();
    }
  }
  if (config.smallImageKey.trim()) {
    payload.smallImageKey = config.smallImageKey.trim();
    if (config.smallImageText.trim()) {
      payload.smallImageText = config.smallImageText.trim();
    }
  }

  if (config.timestampMode === 'elapsed_now') {
    payload.startTimestamp = nowSec;
  } else if (config.timestampMode === 'elapsed_offset') {
    const hours = Math.max(0, Number(config.elapsedHours) || 0);
    const minutes = Math.max(0, Number(config.elapsedMinutes) || 0);
    payload.startTimestamp = nowSec - (hours * 3600 + minutes * 60);
  } else if (config.timestampMode === 'countdown') {
    const mins = Math.max(1, Number(config.countdownMinutes) || 1);
    payload.startTimestamp = nowSec;
    payload.endTimestamp = nowSec + mins * 60;
  }

  if (config.partyEnabled) {
    const cur = Math.max(1, Math.floor(Number(config.partySize) || 1));
    const max = Math.max(cur, Math.floor(Number(config.partyMax) || cur));
    payload.partyId = config.partyId.trim() || 'dqc-party-session';
    payload.partySize = cur;
    payload.partyMax = max;
    payload.partyPrivacy = config.partyPrivacy;
  }

  const validButtons = config.buttons
    .map((b) => ({ label: b.label.trim(), url: b.url.trim() }))
    .filter((b) => b.label.length > 0 && /^https?:\/\//i.test(b.url))
    .slice(0, 2);

  if (validButtons.length > 0) {
    payload.buttons = validButtons;
  }

  return payload;
}

export function validateActivityConfig(config: CustomActivityConfig): string | null {
  const appId = config.appId.trim();
  if (!appId || !/^\d{15,22}$/.test(appId)) {
    return 'Application ID must be a valid numeric Discord Application ID (15–22 digits).';
  }

  if (!config.details.trim() && !config.state.trim()) {
    return 'Enter at least Details or State so Discord has something to display.';
  }

  if (config.partyEnabled) {
    const size = Number(config.partySize);
    const max = Number(config.partyMax);
    if (!Number.isFinite(size) || size < 1 || !Number.isFinite(max) || max < size) {
      return 'Party size must be at least 1 and less than or equal to Max size.';
    }
  }

  for (const [idx, btn] of config.buttons.entries()) {
    const hasLabel = btn.label.trim().length > 0;
    const hasUrl = btn.url.trim().length > 0;
    if (hasLabel !== hasUrl) {
      return `Button ${idx + 1} needs both a label and a URL.`;
    }
    if (hasUrl && !/^https?:\/\//i.test(btn.url.trim())) {
      return `Button ${idx + 1} URL must start with http:// or https://.`;
    }
  }

  return null;
}

export const useCustomActivityStore = createGlobalState(() => {
  const draft = useStorage<CustomActivityConfig>(
    'dqc-custom-activity-draft-v1',
    createDefaultConfig(),
    undefined,
    { mergeDefaults: true },
  );

  // Auto-migrate away from the legacy playground test App ID
  if (draft.value.appId === LEGACY_PLAYGROUND_APP_ID) {
    draft.value.appId = DEFAULT_APP_ID;
    draft.value.displayName = 'Firefox';
  }

  const userTemplates = useStorage<ActivityTemplate[]>('dqc-custom-activity-templates-v1', []);

  if (userTemplates.value.some((t) => t.config.appId === LEGACY_PLAYGROUND_APP_ID)) {
    userTemplates.value = userTemplates.value.map((t) =>
      t.config.appId === LEGACY_PLAYGROUND_APP_ID
        ? { ...t, config: { ...t.config, appId: DEFAULT_APP_ID } }
        : t,
    );
  }

  const rpcStatus = ref<CustomActivityRpcStatus>({
    connected: false,
    app_id: null,
    username: null,
  });

  const activeTemplateName = ref<string | null>(null);
  const selectedTemplateId = ref<string | null>(null);

  const allTemplates = computed<ActivityTemplate[]>(() => [
    ...userTemplates.value,
    ...BUILT_IN_TEMPLATES,
  ]);

  function applyTemplate(template: ActivityTemplate) {
    draft.value = cloneConfig(template.config);
    selectedTemplateId.value = template.id;
  }

  function saveUserTemplate(name: string, description: string): ActivityTemplate {
    const trimmedName = name.trim();
    const newTemplate: ActivityTemplate = {
      id: `user-${nanoid(8)}`,
      name: trimmedName,
      description: description.trim() || 'Saved custom Rich Presence template.',
      category: 'custom',
      builtIn: false,
      config: cloneConfig(draft.value),
    };
    userTemplates.value = [newTemplate, ...userTemplates.value];
    selectedTemplateId.value = newTemplate.id;
    return newTemplate;
  }

  function updateUserTemplate(id: string, name?: string, description?: string): boolean {
    const idx = userTemplates.value.findIndex((t) => t.id === id);
    if (idx === -1) return false;

    const existing = userTemplates.value[idx];
    const updated: ActivityTemplate = {
      ...existing,
      name: name?.trim() || existing.name,
      description: description !== undefined ? description.trim() : existing.description,
      config: cloneConfig(draft.value),
    };
    const next = [...userTemplates.value];
    next[idx] = updated;
    userTemplates.value = next;
    return true;
  }

  function duplicateTemplate(template: ActivityTemplate): ActivityTemplate {
    const copy: ActivityTemplate = {
      id: `user-${nanoid(8)}`,
      name: `${template.name} (Copy)`,
      description: template.description,
      category: 'custom',
      builtIn: false,
      config: cloneConfig(template.config),
    };
    userTemplates.value = [copy, ...userTemplates.value];
    selectedTemplateId.value = copy.id;
    return copy;
  }

  function deleteUserTemplate(id: string) {
    userTemplates.value = userTemplates.value.filter((t) => t.id !== id);
    if (selectedTemplateId.value === id) {
      selectedTemplateId.value = null;
    }
  }

  function resetDraft() {
    draft.value = createDefaultConfig();
    selectedTemplateId.value = null;
  }

  return {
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
  };
});
