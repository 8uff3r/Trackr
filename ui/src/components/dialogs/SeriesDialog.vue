<script setup lang="ts">
import { ref } from 'vue';
import Dialog from '@/components/ui/Dialog.vue';

const props = defineProps<{
  open: boolean;
  mode: 'add' | 'edit';
  initialData?: any;
}>();

const emit = defineEmits<{
  (e: 'update:open', open: boolean): void;
  (e: 'save', data: any): void;
}>();

const formData = ref({
  title: props.initialData?.title || '',
  description: props.initialData?.description || '',
  releaseYear: props.initialData?.releaseYear || new Date().getFullYear(),
  status: props.initialData?.status || 'planned',
  rating: props.initialData?.rating || null,
  notes: props.initialData?.notes || '',
  progress: props.initialData?.progress || 0,
  totalEpisodes: props.initialData?.totalEpisodes || 0
});

const isOpen = ref(props.open);

const handleSave = () => {
  emit('save', formData.value);
  isOpen.value = false;
};

const handleClose = () => {
  isOpen.value = false;
  emit('update:open', false);
};
</script>

<template>
  <Dialog
    :open="isOpen"
    :title="mode === 'add' ? 'Add Series' : 'Edit Series'"
    @update:open="handleClose"
    @confirm="handleSave"
    confirm-text="Save"
  >
    <div class="space-y-4">
      <div>
        <label class="text-sm font-medium">Title</label>
        <input
          v-model="formData.title"
          type="text"
          class="mt-1 flex h-9 w-full rounded-md border border-input bg-transparent px-3 py-1 text-sm shadow-sm transition-colors file:border-0 file:bg-transparent file:text-sm file:font-medium placeholder:text-muted-foreground focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring disabled:cursor-not-allowed disabled:opacity-50"
          placeholder="Enter series title"
        />
      </div>

      <div>
        <label class="text-sm font-medium">Description</label>
        <textarea
          v-model="formData.description"
          class="mt-1 flex min-h-[60px] w-full rounded-md border border-input bg-transparent px-3 py-2 text-sm shadow-sm transition-colors placeholder:text-muted-foreground focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring disabled:cursor-not-allowed disabled:opacity-50"
          placeholder="Enter series description"
        ></textarea>
      </div>

      <div class="grid grid-cols-2 gap-4">
        <div>
          <label class="text-sm font-medium">Release Year</label>
          <input
            v-model="formData.releaseYear"
            type="number"
            class="mt-1 flex h-9 w-full rounded-md border border-input bg-transparent px-3 py-1 text-sm shadow-sm transition-colors file:border-0 file:bg-transparent file:text-sm file:font-medium placeholder:text-muted-foreground focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring disabled:cursor-not-allowed disabled:opacity-50"
            placeholder="2023"
          />
        </div>

        <div>
          <label class="text-sm font-medium">Rating</label>
          <select
            v-model="formData.rating"
            class="mt-1 flex h-9 w-full rounded-md border border-input bg-transparent px-3 py-1 text-sm shadow-sm transition-colors file:border-0 file:bg-transparent file:text-sm file:font-medium placeholder:text-muted-foreground focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring disabled:cursor-not-allowed disabled:opacity-50"
          >
            <option :value="null">No rating</option>
            <option v-for="n in 10" :key="n" :value="n">{{ n }}</option>
          </select>
        </div>
      </div>

      <div class="grid grid-cols-2 gap-4">
        <div>
          <label class="text-sm font-medium">Watched Episodes</label>
          <input
            v-model="formData.progress"
            type="number"
            class="mt-1 flex h-9 w-full rounded-md border border-input bg-transparent px-3 py-1 text-sm shadow-sm transition-colors file:border-0 file:bg-transparent file:text-sm file:font-medium placeholder:text-muted-foreground focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring disabled:cursor-not-allowed disabled:opacity-50"
            placeholder="0"
          />
        </div>

        <div>
          <label class="text-sm font-medium">Total Episodes</label>
          <input
            v-model="formData.totalEpisodes"
            type="number"
            class="mt-1 flex h-9 w-full rounded-md border border-input bg-transparent px-3 py-1 text-sm shadow-sm transition-colors file:border-0 file:bg-transparent file:text-sm file:font-medium placeholder:text-muted-foreground focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring disabled:cursor-not-allowed disabled:opacity-50"
            placeholder="0"
          />
        </div>
      </div>

      <div>
        <label class="text-sm font-medium">Status</label>
        <select
          v-model="formData.status"
          class="mt-1 flex h-9 w-full rounded-md border border-input bg-transparent px-3 py-1 text-sm shadow-sm transition-colors file:border-0 file:bg-transparent file:text-sm file:font-medium placeholder:text-muted-foreground focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring disabled:cursor-not-allowed disabled:opacity-50"
        >
          <option value="planned">Planned</option>
          <option value="watching">Watching</option>
          <option value="completed">Completed</option>
          <option value="dropped">Dropped</option>
        </select>
      </div>

      <div>
        <label class="text-sm font-medium">Notes</label>
        <textarea
          v-model="formData.notes"
          class="mt-1 flex min-h-[60px] w-full rounded-md border border-input bg-transparent px-3 py-2 text-sm shadow-sm transition-colors placeholder:text-muted-foreground focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring disabled:cursor-not-allowed disabled:opacity-50"
          placeholder="Add any notes about this series"
        ></textarea>
      </div>
    </div>
  </Dialog>
</template>