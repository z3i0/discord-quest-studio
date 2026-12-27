export type MobileActivityKind = 0 | 2 | 3 | 5;
export type MobileTimestampMode = 'none' | 'elapsed_now' | 'elapsed_offset' | 'countdown';

export interface MobileActivityButton {
  label: string;
  url: string;
}

export interface MobileActivityConfig {
  appId: string;
  displayName: string;
  activityKind: MobileActivityKind;
  details: string;
  state: string;
  largeImageKey: string;
  largeImageText: string;
  smallImageKey: string;
  smallImageText: string;
  timestampMode: MobileTimestampMode;
  elapsedHours: number;
  elapsedMinutes: number;
  countdownMinutes: number;
  partyEnabled: boolean;
  partyId: string;
  partySize: number;
  partyMax: number;
  partyPrivacy: 0 | 1;
  buttons: MobileActivityButton[];
  instance: boolean;
}

export interface MobileActivityTemplate {
  id: string;
  name: string;
  description: string;
  category: 'gaming' | 'coding' | 'media' | 'focus' | 'social' | 'custom';
  builtIn: boolean;
  config: MobileActivityConfig;
}

export const DEFAULT_MOBILE_ACTIVITY: MobileActivityConfig = {
  appId: '',
  displayName: 'Firefox',
  activityKind: 0,
  details: 'Chilling in Discord',
  state: 'Using Quest Studio',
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

export function cloneMobileActivity(config: MobileActivityConfig): MobileActivityConfig {
  return { ...config, buttons: config.buttons.map((button) => ({ ...button })) };
}

const base = (overrides: Partial<MobileActivityConfig>): MobileActivityConfig => ({
  ...DEFAULT_MOBILE_ACTIVITY,
  ...overrides,
  buttons: overrides.buttons?.map((button) => ({ ...button })) ?? [],
});

export const BUILT_IN_MOBILE_TEMPLATES: MobileActivityTemplate[] = [
  {
    id: 'builtin-ranked-grind',
    name: 'Ranked Grind',
    description: 'Competitive gaming status with party size and elapsed timer.',
    category: 'gaming',
    builtIn: true,
    config: base({
      appId: '',
      displayName: 'VALORANT',
      details: 'Competitive Match — Overtime',
      state: 'In a Squad',
      largeImageText: 'Competitive Arena',
      smallImageText: 'Online',
      elapsedMinutes: 45,
      partyEnabled: true,
      partyId: 'ranked-squad-01',
      partySize: 3,
      partyMax: 5,
      instance: true,
    }),
  },
  {
    id: 'builtin-deep-coding',
    name: 'Deep Coding',
    description: 'Developer presence with a repository button and elapsed timer.',
    category: 'coding',
    builtIn: true,
    config: base({
      appId: '',
      displayName: 'Godot Engine',
      details: 'Editing project files',
      state: 'Workspace: discord-quest-studio',
      largeImageText: 'TypeScript + Rust',
      smallImageText: 'Tauri v2',
      timestampMode: 'elapsed_offset',
      elapsedHours: 1,
      elapsedMinutes: 15,
      buttons: [{ label: 'View GitHub', url: 'https://github.com' }],
    }),
  },
  {
    id: 'builtin-movie-night',
    name: 'Movie & Anime Night',
    description: 'Watching status with a countdown and party details.',
    category: 'media',
    builtIn: true,
    config: base({
      activityKind: 3,
      details: 'Episode 12 — Season Finale',
      state: '4K HDR • Watch Party',
      largeImageText: 'Now Playing',
      smallImageText: 'Playing',
      timestampMode: 'countdown',
      countdownMinutes: 42,
      partyEnabled: true,
      partyId: 'watch-party-01',
      partySize: 2,
      partyMax: 6,
      partyPrivacy: 1,
    }),
  },
  {
    id: 'builtin-lofi-radio',
    name: 'Lo-Fi Radio',
    description: 'Listening presence for music, podcasts, or chill playlists.',
    category: 'media',
    builtIn: true,
    config: base({
      activityKind: 2,
      details: 'Late Night Lo-Fi Radio',
      state: 'Chill Beats to Relax & Code To',
      largeImageText: '24/7 Lo-Fi Stream',
      smallImageText: 'Listening',
      elapsedMinutes: 20,
    }),
  },
  {
    id: 'builtin-pomodoro-focus',
    name: 'Pomodoro Focus',
    description: 'Study or deep work sprint with a 25-minute countdown.',
    category: 'focus',
    builtIn: true,
    config: base({
      activityKind: 5,
      details: 'Pomodoro Sprint 2 of 4',
      state: 'Heads Down • Do Not Disturb',
      largeImageText: 'Focus Timer',
      smallImageText: 'Active',
      timestampMode: 'countdown',
      countdownMinutes: 25,
      partyMax: 1,
    }),
  },
  {
    id: 'builtin-live-stream',
    name: 'Live Broadcast',
    description: 'Creator presence with clickable stream and community links.',
    category: 'social',
    builtIn: true,
    config: base({
      activityKind: 3,
      details: 'Live Now — Building Cool Stuff',
      state: 'Chatting with Community',
      largeImageText: 'On Air',
      smallImageText: 'LIVE',
      buttons: [
        { label: 'Watch Stream', url: 'https://twitch.tv' },
        { label: 'Join Community', url: 'https://discord.com' },
      ],
    }),
  },
];

export function normalizeDiscordApplicationId(value: string): string {
  return value
    .trim()
    .replace(/[٠-٩]/g, (digit) => String(digit.charCodeAt(0) - 0x0660))
    .replace(/[۰-۹]/g, (digit) => String(digit.charCodeAt(0) - 0x06f0))
    .replace(/[０-９]/g, (digit) => String(digit.charCodeAt(0) - 0xff10))
    .replace(/[\s\u200b-\u200f\u2060\ufeff]/g, '');
}

export function validateMobileActivity(config: MobileActivityConfig): string | null {
  if (!/^\d{15,22}$/.test(normalizeDiscordApplicationId(config.appId))) {
    return 'Application ID must contain 15–22 digits.';
  }
  if (!config.details.trim() && !config.state.trim()) {
    return 'Enter at least Details or State.';
  }
  if (config.partyEnabled) {
    if (config.partySize < 1 || config.partyMax < config.partySize) {
      return 'Party size must be at least 1 and cannot exceed the maximum size.';
    }
  }
  if (config.buttons.length > 2) return 'Discord activities support at most two buttons.';
  for (const [index, button] of config.buttons.entries()) {
    const hasLabel = Boolean(button.label.trim());
    const hasUrl = Boolean(button.url.trim());
    if (hasLabel !== hasUrl) return `Button ${index + 1} needs both a label and a URL.`;
    if (hasUrl && !/^https?:\/\//i.test(button.url.trim())) {
      return `Button ${index + 1} URL must start with http:// or https://.`;
    }
  }
  for (const [label, value] of [
    ['Large image URL', config.largeImageKey],
    ['Small image URL', config.smallImageKey],
  ] as const) {
    if (!value.trim()) continue;
    try {
      const url = new URL(value.trim());
      if (url.protocol !== 'https:') return `${label} must use HTTPS.`;
    } catch {
      return `${label} is not a valid URL.`;
    }
  }
  return null;
}
