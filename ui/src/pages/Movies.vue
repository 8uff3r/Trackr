<script setup lang=\"ts\">
import { ref } from 'vue';
import MovieDialog from '@/components/dialogs/MovieDialog.vue';

const showDialog = ref(false);
const dialogMode = ref<'add' | 'edit'>('add');
const editingMovie = ref(null);

// Mock data for movies
const movies = ref([
  {
    id: 1,
    title: 'Inception',
    description: 'A thief who steals corporate secrets through dream-sharing technology is given the task of planting an idea into the mind of a C.E.O.',
    releaseYear: 2010,
    status: 'completed',
    rating: 8.8,
    notes: 'Amazing visual effects and plot twists'
  },
  {
    id: 2,
    title: 'The Dark Knight',
    description: 'When the menace known as the Joker wreaks havoc and chaos on the people of Gotham, Batman must accept one of the greatest psychological and physical tests of his ability to fight injustice.',
    releaseYear: 2008,
    status: 'planned',
    rating: 9.0,
    notes: ''
  },
  {
    id: 3,
    title: 'Interstellar',
    description: 'A team of explorers travel through a wormhole in space in an attempt to ensure humanity\'s survival.',
    releaseYear: 2014,
    status: 'watching',
    rating: 8.6,
    notes: 'Halfway through, need to finish'
  }
]);

const openAddDialog = () => {
  dialogMode.value = 'add';
  editingMovie.value = null;
  showDialog.value = true;
};

const openEditDialog = (movie: any) => {
  dialogMode.value = 'edit';
  editingMovie.value = movie;
  showDialog.value = true;
};

const handleSaveMovie = (data: any) => {
  if (dialogMode.value === 'add') {
    // Add new movie
    const newMovie = {
      id: movies.value.length + 1,
      ...data
    };
    movies.value.push(newMovie);
  } else {
    // Update existing movie
    const index = movies.value.findIndex(m => m.id === editingMovie.value.id);
    if (index !== -1) {
      movies.value[index] = { ...editingMovie.value, ...data };
    }
  }
};
</script>

<template>
  <div class=\"container mx-auto px-4 py-8\">
    <div class=\"mb-6 flex items-center justify-between\">
      <h1 class=\"text-3xl font-bold\">Movies</h1>
      <button
        @click=\"openAddDialog\"
        class=\"inline-flex items-center justify-center rounded-md bg-primary px-4 py-2 text-sm font-medium text-primary-foreground shadow transition-colors hover:bg-primary/90 focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring disabled:pointer-events-none disabled:opacity-50\"
      >
        <svg
          xmlns=\"http://www.w3.org/2000/svg\"
          width=\"16\"
          height=\"16\"
          viewBox=\"0 0 24 24\"
          fill=\"none\"
          stroke=\"currentColor\"
          stroke-width=\"2\"
          stroke-linecap=\"round\"
          stroke-linejoin=\"round\"
          class=\"mr-2 h-4 w-4\"
        >
          <path d=\"M5 12h14\" />
          <path d=\"M12 5v14\" />
        </svg>
        Add Movie
      </button>
    </div>

    <div class=\"mb-6 flex items-center gap-2\">
      <div class=\"relative flex-1\">
        <input
          type=\"text\"
          placeholder=\"Search movies...\"
          class=\"flex h-10 w-full rounded-md border border-input bg-background px-3 py-2 text-sm ring-offset-background file:border-0 file:bg-transparent file:text-sm file:font-medium placeholder:text-muted-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 disabled:cursor-not-allowed disabled:opacity-50\"
        />
        <svg
          xmlns=\"http://www.w3.org/2000/svg\"
          width=\"16\"
          height=\"16\"
          viewBox=\"0 0 24 24\"
          fill=\"none\"
          stroke=\"currentColor\"
          stroke-width=\"2\"
          stroke-linecap=\"round\"
          stroke-linejoin=\"round\"
          class=\"absolute right-3 top-1/2 h-4 w-4 -translate-y-1/2 text-muted-foreground\"
        >
          <circle cx=\"11\" cy=\"11\" r=\"8\" />
          <path d=\"m21 21-4.3-4.3\" />
        </svg>
      </div>
      <select
        class=\"flex h-10 w-full rounded-md border border-input bg-background px-3 py-2 text-sm ring-offset-background file:border-0 file:bg-transparent file:text-sm file:font-medium placeholder:text-muted-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 disabled:cursor-not-allowed disabled:opacity-50 md:w-40\"
      >
        <option value=\"\">All Status</option>
        <option value=\"planned\">Planned</option>
        <option value=\"watching\">Watching</option>
        <option value=\"completed\">Completed</option>
        <option value=\"dropped\">Dropped</option>
      </select>
    </div>

    <div class=\"grid grid-cols-1 gap-6 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4\">
      <!-- Movie Card -->
      <div
        v-for=\"movie in movies\"
        :key=\"movie.id\"
        class=\"rounded-lg border bg-card shadow-sm\"
      >
        <div class=\"aspect-[2/3] overflow-hidden rounded-t-lg bg-muted\">
          <div class=\"h-full w-full bg-gray-200 dark:bg-gray-700\" />
        </div>
        <div class=\"p-4\">
          <div class=\"mb-2 flex items-start justify-between\">
            <h3 class=\"font-semibold\">{{ movie.title }}</h3>
            <div v-if=\"movie.rating\" class=\"flex items-center gap-1\">
              <svg
                xmlns=\"http://www.w3.org/2000/svg\"
                width=\"16\"
                height=\"16\"
                viewBox=\"0 0 24 24\"
                fill=\"none\"
                stroke=\"currentColor\"
                stroke-width=\"2\"
                stroke-linecap=\"round\"
                stroke-linejoin=\"round\"
                class=\"h-4 w-4 text-yellow-500\"
              >
                <polygon
                  points=\"12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2\"
                />
              </svg>
              <span class=\"text-sm\">{{ movie.rating }}</span>
            </div>
          </div>
          <p class=\"mb-3 text-sm text-muted-foreground\">
            {{ movie.releaseYear }} • Sci-Fi, Action
          </p>
          <div class=\"flex items-center justify-between\">
            <span
              class=\"inline-flex items-center rounded-full px-2.5 py-0.5 text-xs font-medium\"
              :class=\"{
                'bg-blue-100 text-blue-800 dark:bg-blue-900 dark:text-blue-100':
                  movie.status === 'completed',
                'bg-yellow-100 text-yellow-800 dark:bg-yellow-900 dark:text-yellow-100':
                  movie.status === 'planned',
                'bg-green-100 text-green-800 dark:bg-green-900 dark:text-green-100':
                  movie.status === 'watching',
                'bg-red-100 text-red-800 dark:bg-red-900 dark:text-red-100':
                  movie.status === 'dropped'
              }\"
            >
              {{ movie.status.charAt(0).toUpperCase() + movie.status.slice(1) }}
            </span>
            <button
              @click=\"openEditDialog(movie)\"
              class=\"text-sm text-primary hover:underline\"
            >
              Edit
            </button>
          </div>
        </div>
      </div>

      <!-- Add Movie Card -->
      <div
        @click=\"openAddDialog\"
        class=\"flex aspect-[2/3] cursor-pointer flex-col items-center justify-center rounded-lg border-2 border-dashed border-muted-foreground/25 hover:border-primary/50\"
      >
        <svg
          xmlns=\"http://www.w3.org/2000/svg\"
          width=\"24\"
          height=\"24\"
          viewBox=\"0 0 24 24\"
          fill=\"none\"
          stroke=\"currentColor\"
          stroke-width=\"2\"
          stroke-linecap=\"round\"
          stroke-linejoin=\"round\"
          class=\"mb-2 h-8 w-8 text-muted-foreground\"
        >
          <path d=\"M5 12h14\" />
          <path d=\"M12 5v14\" />
        </svg>
        <span class=\"text-sm text-muted-foreground\">Add Movie</span>
      </div>
    </div>

    <!-- Movie Dialog -->
    <MovieDialog
      :open=\"showDialog\"
      :mode=\"dialogMode\"
      :initial-data=\"editingMovie\"
      @update:open=\"showDialog = $event\"
      @save=\"handleSaveMovie\"
    />
  </div>
</template>