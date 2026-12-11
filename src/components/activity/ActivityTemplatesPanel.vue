<script setup lang="ts">
import { computed, ref } from 'vue';
import {
  CheckIcon,
  CopyIcon,
  PlayIcon,
  PlusIcon,
  SearchIcon,
  SparklesIcon,
  Trash2Icon,
} from '@lucide/vue';
import {
  getActivityKindPrefix,
  type ActivityTemplate,
  type TemplateCategory,
} from '@/composables/custom-activity';
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from '@/components/ui/alert-dialog';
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
import { Input } from '@/components/ui/input';
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group';

const props = defineProps<{
  templates: ActivityTemplate[];
  selectedTemplateId: string | null;
  isBusy: boolean;
}>();

const emit = defineEmits<{
  apply: [template: ActivityTemplate];
  applyAndRun: [template: ActivityTemplate];
  duplicate: [template: ActivityTemplate];
  delete: [id: string];
  saveNew: [name: string, description: string];
}>();

const searchQuery = ref('');
const sourceFilter = ref<'all' | 'custom' | 'builtin'>('all');
const showSaveForm = ref(false);
const newTemplateName = ref('');
const newTemplateDescription = ref('');
const templateToDelete = ref<ActivityTemplate | null>(null);

const filteredTemplates = computed(() => {
  const q = searchQuery.value.trim().toLowerCase();
  return props.templates.filter((tpl) => {
    if (sourceFilter.value === 'custom' && tpl.builtIn) return false;
    if (sourceFilter.value === 'builtin' && !tpl.builtIn) return false;
    if (!q) return true;
    return (
      tpl.name.toLowerCase().includes(q) ||
      tpl.description.toLowerCase().includes(q) ||
      tpl.category.toLowerCase().includes(q) ||
      tpl.config.details.toLowerCase().includes(q) ||
      tpl.config.state.toLowerCase().includes(q)
    );
  });
});

function handleSourceFilterChange(value: unknown) {
  if (value === 'all' || value === 'custom' || value === 'builtin') {
    sourceFilter.value = value;
  }
}

function categoryLabel(category: TemplateCategory): string {
  switch (category) {
    case 'gaming':
      return 'Gaming';
    case 'coding':
      return 'Coding';
    case 'media':
      return 'Media';
    case 'focus':
      return 'Focus';
    case 'social':
      return 'Social';
    default:
      return 'Custom';
  }
}

function handleSaveSubmit() {
  if (!newTemplateName.value.trim()) return;
  emit('saveNew', newTemplateName.value.trim(), newTemplateDescription.value.trim());
  newTemplateName.value = '';
  newTemplateDescription.value = '';
  showSaveForm.value = false;
}

function confirmDelete() {
  if (templateToDelete.value) {
    emit('delete', templateToDelete.value.id);
    templateToDelete.value = null;
  }
}
</script>

<template>
  <Card>
    <CardHeader>
      <div class="flex flex-wrap items-start justify-between gap-3">
        <div class="flex flex-col gap-1">
          <CardTitle>Activity Templates</CardTitle>
          <CardDescription>
            Pick a preset to fill the editor instantly, or save your own reusable templates.
          </CardDescription>
        </div>

        <Button
          size="sm"
          :variant="showSaveForm ? 'secondary' : 'outline'"
          @click="showSaveForm = !showSaveForm"
        >
          <PlusIcon data-icon="inline-start" />
          Save Current as Template
        </Button>
      </div>
    </CardHeader>

    <CardContent class="flex flex-col gap-4">
      <!-- Inline Save New Template Form -->
      <div
        v-if="showSaveForm"
        class="flex flex-col gap-3 rounded-lg border border-border bg-muted/30 p-4"
      >
        <div class="grid gap-3 sm:grid-cols-2">
          <div class="flex flex-col gap-1.5">
            <label for="new-template-name" class="text-xs font-medium text-foreground">
              Template Name
            </label>
            <Input
              id="new-template-name"
              v-model="newTemplateName"
              placeholder="e.g. Late Night Grinding"
              maxlength="48"
              @keyup.enter="handleSaveSubmit"
            />
          </div>
          <div class="flex flex-col gap-1.5">
            <label for="new-template-desc" class="text-xs font-medium text-foreground">
              Short Description (optional)
            </label>
            <Input
              id="new-template-desc"
              v-model="newTemplateDescription"
              placeholder="e.g. Custom squad RPC with timer"
              maxlength="100"
              @keyup.enter="handleSaveSubmit"
            />
          </div>
        </div>
        <div class="flex items-center justify-end gap-2">
          <Button variant="ghost" size="sm" @click="showSaveForm = false">
            Cancel
          </Button>
          <Button
            size="sm"
            :disabled="!newTemplateName.trim()"
            @click="handleSaveSubmit"
          >
            <CheckIcon data-icon="inline-start" />
            Save Template
          </Button>
        </div>
      </div>

      <!-- Filter & Search Controls -->
      <div class="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
        <div class="relative flex-1 sm:max-w-xs">
          <SearchIcon class="pointer-events-none absolute top-1/2 left-2.5 size-4 -translate-y-1/2 text-muted-foreground" />
          <Input
            v-model="searchQuery"
            placeholder="Search templates..."
            class="pl-8"
            aria-label="Search templates"
          />
        </div>

        <ToggleGroup
          type="single"
          variant="outline"
          size="sm"
          :model-value="sourceFilter"
          @update:model-value="handleSourceFilterChange"
        >
          <ToggleGroupItem value="all">All</ToggleGroupItem>
          <ToggleGroupItem value="custom">My Templates</ToggleGroupItem>
          <ToggleGroupItem value="builtin">Built-in</ToggleGroupItem>
        </ToggleGroup>
      </div>

      <!-- Empty State -->
      <Empty v-if="filteredTemplates.length === 0" class="py-8">
        <EmptyHeader>
          <EmptyMedia variant="icon">
            <SparklesIcon />
          </EmptyMedia>
          <EmptyTitle>
            {{ sourceFilter === 'custom' ? 'No custom templates yet' : 'No matching templates' }}
          </EmptyTitle>
          <EmptyDescription>
            {{
              sourceFilter === 'custom'
                ? 'Customize an activity below and click "Save Current as Template" to build your library.'
                : 'Try adjusting your search query or switching template filters.'
            }}
          </EmptyDescription>
        </EmptyHeader>
      </Empty>

      <!-- Templates Grid -->
      <div v-else class="grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
        <div
          v-for="tpl in filteredTemplates"
          :key="tpl.id"
          class="flex flex-col justify-between gap-3 rounded-xl border p-4 transition-colors"
          :class="
            selectedTemplateId === tpl.id
              ? 'border-primary bg-accent/40'
              : 'border-border bg-card hover:bg-accent/20'
          "
        >
          <div class="flex flex-col gap-2">
            <div class="flex items-start justify-between gap-2">
              <h3 class="truncate text-sm font-semibold text-foreground">
                {{ tpl.name }}
              </h3>
              <Badge :variant="tpl.builtIn ? 'secondary' : 'default'" class="shrink-0 text-[10px]">
                {{ tpl.builtIn ? categoryLabel(tpl.category) : 'Saved' }}
              </Badge>
            </div>

            <p class="line-clamp-2 text-xs text-muted-foreground">
              {{ tpl.description }}
            </p>

            <div class="rounded-md bg-muted/50 px-2.5 py-1.5 text-[11px] text-muted-foreground">
              <span class="font-medium text-foreground">
                {{ getActivityKindPrefix(tpl.config.activityKind) }}:
              </span>
              <span class="ml-1 truncate">
                {{ tpl.config.details || tpl.config.state || tpl.config.displayName }}
              </span>
            </div>
          </div>

          <div class="flex flex-wrap items-center gap-1.5 pt-1">
            <Button
              size="sm"
              variant="secondary"
              class="flex-1"
              @click="emit('apply', tpl)"
            >
              Load
            </Button>
            <Button
              size="sm"
              class="flex-1"
              :disabled="isBusy"
              @click="emit('applyAndRun', tpl)"
            >
              <PlayIcon data-icon="inline-start" />
              Run
            </Button>
            <Button
              size="icon-sm"
              variant="ghost"
              aria-label="Duplicate template"
              @click="emit('duplicate', tpl)"
            >
              <CopyIcon />
            </Button>
            <Button
              v-if="!tpl.builtIn"
              size="icon-sm"
              variant="ghost"
              class="text-destructive hover:text-destructive"
              aria-label="Delete template"
              @click="templateToDelete = tpl"
            >
              <Trash2Icon />
            </Button>
          </div>
        </div>
      </div>
    </CardContent>
  </Card>

  <AlertDialog
    :open="!!templateToDelete"
    @update:open="(open) => { if (!open) templateToDelete = null; }"
  >
    <AlertDialogContent>
      <AlertDialogHeader>
        <AlertDialogTitle>Delete template?</AlertDialogTitle>
        <AlertDialogDescription>
          This will permanently remove "{{ templateToDelete?.name }}" from your saved templates.
        </AlertDialogDescription>
      </AlertDialogHeader>
      <AlertDialogFooter>
        <AlertDialogCancel>Cancel</AlertDialogCancel>
        <AlertDialogAction @click="confirmDelete">Delete</AlertDialogAction>
      </AlertDialogFooter>
    </AlertDialogContent>
  </AlertDialog>
</template>
