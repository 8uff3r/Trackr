<script setup lang="ts">
import { ref } from 'vue';
import SeriesDialog from '@/components/dialogs/SeriesDialog.vue';

const showDialog = ref(false);
const dialogMode = ref<'add' | 'edit'>('add');
const editingSeries = ref(null);

// Mock data for series
const series = ref([
  {
    id: 1,
    title: 'Breaking Bad',
    description: 'A high school chemistry teacher diagnosed with inoperable lung cancer turns to manufacturing and selling methamphetamine in order to secure his family\'s future.',
    releaseYear: 2008,
    status: 'completed',
    rating: 9.5,
    notes: 'One of the best series ever made',
    progress: 62,
    totalEpisodes: 62
  },
  {
    id: 2,
    title: 'Stranger Things',
    description: 'When a young boy vanishes, a small town uncovers a mystery involving secret experiments, terrifying supernatural forces and one strange little girl.',
    releaseYear: 2016,
    status: 'watching',
    rating: 8.7,
    notes: 'Currently watching Season 3',
    progress: 25,
    totalEpisodes: 34
  }
]);

const openAddDialog = () => {
  dialogMode.value = 'add';
  editingSeries.value = null;
  showDialog.value = true;
};

const openEditDialog = (show: any) => {
  dialogMode.value = 'edit';
  editingSeries.value = show;
  showDialog.value = true;
};

const handleSaveSeries = (data: any) => {
  if (dialogMode.value === 'add') {
    // Add new series
    const newSeries = {
      id: series.value.length + 1,
      ...data
    };
    series.value.push(newSeries);
  } else {
    // Update existing series
    const index = series.value.findIndex(s => s.id === editingSeries.value.id);
    if (index !== -1) {
      series.value[index] = { ...editingSeries.value, ...data };
    }
  }
};
</script>

<template>
  <div class="container mx-auto px-4 py-8">
    <div class="mb-6 flex items-center justify-between">
      <h1 class="text-3xl font-bold">Series</h1>
      <button
        @click="openAddDialog"
        class="inline-flex items-center justify-center rounded-md bg-primary px-4 py-2 text-sm font-medium text-primary-foreground shadow transition-colors hover:bg-primary/90 focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring disabled:pointer-events-none disabled:opacity-50"
      >
        <svg
          xmlns="http://www.w3.org/2000/svg"
          width="16"
          height="16"
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          stroke-width="2"
          stroke-linecap="round"
          stroke-linejoin="round"
          class="mr-2 h-4 w-4"
        >
          <path d="M5 12h14" />
          <path d="M12 5v14" />
        </svg>
        Add Series
      </button>
    </div>

    <div class="mb-6 flex items-center gap-2">
      <div class="relative flex-1">
        <input
          type="text"
          placeholder="Search series..."
          class="flex h-10 w-full rounded-md border border-input bg-background px-3 py-2 text-sm ring-offset-background file:border-0 file:bg-transparent file:text-sm file:font-medium placeholder:text-muted-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 disabled:cursor-not-allowed disabled:opacity-50"
        />
        <svg
          xmlns="http://www.w3.org/2000/svg"
          width="16"
          height="16"
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          stroke-width="2"
          stroke-linecap="round"
          stroke-linejoin="round"
          class="absolute right-3 top-1/2 h-4 w-4 -translate-y-1/2 text-muted-foreground"
        >
          <circle cx="11" cy="11" r="8" />
          <path d="m21 21-4.3-4.3" />
        </svg>
      </div>
      <select
        class="flex h-10 w-full rounded-md border border-input bg-background px-3 py-2 text-sm ring-offset-background file:border-0 file:bg-transparent file:text-sm file:font-medium placeholder:text-muted-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 disabled:cursor-not-allowed disabled:opacity-50 md:w-40"
      >
        <option value="">All Status</option>
        <option value="planned">Planned</option>
        <option value="watching">Watching</option>
        <option value="completed">Completed</option>
        <option value="dropped">Dropped</option>
      </select>
    </div>

    <div class="grid grid-cols-1 gap-6 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4">
      <!-- Series Card -->
      <div
        v-for="show in series"
        :key="show.id"
        class="rounded-lg border bg-card shadow-sm"
      >
        <div class="aspect-[2/3] overflow-hidden rounded-t-lg bg-muted">
          <div class="h-full w-full bg-gray-200 dark:bg-gray-700" />
        </div>
        <div class="p-4">
          <div class="mb-2 flex items-start justify-between">
            <h3 class="font-semibold">{{ show.title }}</h3>
            <div v-if="show.rating" class="flex items-center gap-1">
              <svg
                xmlns="http://www.w3.org/2000/svg"
                width="16"
                height="16"
                viewBox="0 0 24 24"
                fill="none"
                stroke="currentColor"
                stroke-width="2"
                stroke-linecap="round"
                stroke-linejoin="round"
                class="h-4 w-4 text-yellow-500"
              >
                <polygon
                  points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"
                />
              </svg>
              <span class="text-sm">{{ show.rating }}</span>
            </div>
          </div>
          <p class="mb-3 text-sm text-muted-foreground">
            {{ show.releaseYear }}-2024 • Drama, Fantasy, Horror
          </p>
          <div class="mb-3">
            <div class="mb-1 flex justify-between text-sm">
              <span>Progress</span>
              <span>{{ show.progress }}/{{ show.totalEpisodes }}</span>
            </div>
            <div class="h-2 w-full rounded-full bg-muted">
              <div
                class="h-2 rounded-full bg-primary"
                :style="{
                  width: show.totalEpisodes > 0 ? (show.progress / show.totalEpisodes) * 100 + '%' : '0%'
                }"
              ></div>
            </div>
          </div>
          <div class="flex items-center justify-between">
            <span
              class="inline-flex items-center rounded-full px-2.5 py-0.5 text-xs font-medium"
              :class="{
                'bg-blue-100 text-blue-800 dark:bg-blue-900 dark:text-blue-100':
                  show.status === 'completed',
                'bg-yellow-100 text-yellow-800 dark:bg-yellow-900 dark:text-yellow-100':
                  show.status === 'planned',
                'bg-green-100 text-green-800 dark:bg-green-900 dark:text-green-100':
                  show.status === 'watching',
                'bg-red-100 text-red-800 dark:bg-red-900 dark:text-red-100':
                  show.status === 'dropped'
              }"
            >
              {{ show.status.charAt(0).toUpperCase() + show.status.slice(1) }}
            </span>
            <button
              @click="openEditDialog(show)"
              class="text-sm text-primary hover:underline"
            >
              Edit
            </button>
          </div>
        </div>
      </div>

      <!-- Add Series Card -->
      <div
        @click="openAddDialog"
        class="flex aspect-[2/3] cursor-pointer flex-col items-center justify-center rounded-lg border-2 border-dashed border-muted-foreground/25 hover:border-primary/50"
      >
        <svg
          xmlns="http://www.w3.org/2000/svg"
          width="24"
          height="24"
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          stroke-width="2"
          stroke-linecap="round"
          stroke-linejoin="round"
          class="mb-2 h-8 w-8 text-muted-foreground"
        >
          <path d="M5 12h14" />
          <path d="M12 5v14" />
        </svg>
        <span class="text-sm text-muted-foreground">Add Series</span>
      </div>
    </div>

    <!-- Series Dialog -->
    <SeriesDialog
      :open="showDialog"
      :mode="dialogMode"
      :initial-data="editingSeries"
      @update:open="showDialog = $event"
      @save="handleSaveSeries"
    />
  </div>
</template>