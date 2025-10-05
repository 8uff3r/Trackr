<script setup lang=\"ts\">
import { ref } from 'vue';
import GameDialog from '@/components/dialogs/GameDialog.vue';

const showDialog = ref(false);
const dialogMode = ref<'add' | 'edit'>('add');
const editingGame = ref(null);

// Mock data for games
const games = ref([
  {
    id: 1,
    title: 'The Witcher 3',
    description: 'An open world action RPG set in a dark fantasy universe. Play as Geralt of Rivia, a monster slayer whose adopted daughter has been stolen.',
    releaseYear: 2015,
    status: 'playing',
    rating: 9.2,
    notes: 'Currently exploring the open world',
    progress: 78
  },
  {
    id: 2,
    title: 'Red Dead Redemption 2',
    description: 'An epic tale of life in America at the dawn of the modern age. The game's vast and atmospheric world provides the foundation for a brand new online multiplayer experience.',
    releaseYear: 2018,
    status: 'completed',
    rating: 9.4,
    notes: 'Finished the main story and side quests',
    progress: 100
  }
]);

const openAddDialog = () => {
  dialogMode.value = 'add';
  editingGame.value = null;
  showDialog.value = true;
};

const openEditDialog = (game: any) => {
  dialogMode.value = 'edit';
  editingGame.value = game;
  showDialog.value = true;
};

const handleSaveGame = (data: any) => {
  if (dialogMode.value === 'add') {
    // Add new game
    const newGame = {
      id: games.value.length + 1,
      ...data
    };
    games.value.push(newGame);
  } else {
    // Update existing game
    const index = games.value.findIndex(g => g.id === editingGame.value.id);
    if (index !== -1) {
      games.value[index] = { ...editingGame.value, ...data };
    }
  }
};
</script>

<template>
  <div class=\"container mx-auto px-4 py-8\">
    <div class=\"mb-6 flex items-center justify-between\">
      <h1 class=\"text-3xl font-bold\">Games</h1>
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
        Add Game
      </button>
    </div>

    <div class=\"mb-6 flex items-center gap-2\">
      <div class=\"relative flex-1\">
        <input
          type=\"text\"
          placeholder=\"Search games...\"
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
        <option value=\"playing\">Playing</option>
        <option value=\"completed\">Completed</option>
        <option value=\"dropped\">Dropped</option>
      </select>
    </div>

    <div class=\"grid grid-cols-1 gap-6 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4\">
      <!-- Game Card -->
      <div
        v-for=\"game in games\"
        :key=\"game.id\"
        class=\"rounded-lg border bg-card shadow-sm\"
      >
        <div class=\"aspect-[3/2] overflow-hidden rounded-t-lg bg-muted\">
          <div class=\"h-full w-full bg-gray-200 dark:bg-gray-700\" />
        </div>
        <div class=\"p-4\">
          <div class=\"mb-2 flex items-start justify-between\">
            <h3 class=\"font-semibold\">{{ game.title }}</h3>
            <div v-if=\"game.rating\" class=\"flex items-center gap-1\">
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
              <span class=\"text-sm\">{{ game.rating }}</span>
            </div>
          </div>
          <p class=\"mb-3 text-sm text-muted-foreground\">
            {{ game.releaseYear }} • RPG, Action
          </p>
          <div class=\"mb-3\">
            <div class=\"mb-1 flex justify-between text-sm\">
              <span>Completion</span>
              <span>{{ game.progress }}%</span>
            </div>
            <div class=\"h-2 w-full rounded-full bg-muted\">
              <div
                class=\"h-2 rounded-full bg-primary\"
                :style=\"{ width: game.progress + '%' }\"
              ></div>
            </div>
          </div>
          <div class=\"flex items-center justify-between\">
            <span
              class=\"inline-flex items-center rounded-full px-2.5 py-0.5 text-xs font-medium\"
              :class=\"{
                'bg-blue-100 text-blue-800 dark:bg-blue-900 dark:text-blue-100':
                  game.status === 'completed',
                'bg-yellow-100 text-yellow-800 dark:bg-yellow-900 dark:text-yellow-100':
                  game.status === 'planned',
                'bg-green-100 text-green-800 dark:bg-green-900 dark:text-green-100':
                  game.status === 'playing',
                'bg-red-100 text-red-800 dark:bg-red-900 dark:text-red-100':
                  game.status === 'dropped'
              }\"
            >
              {{ game.status.charAt(0).toUpperCase() + game.status.slice(1) }}
            </span>
            <button
              @click=\"openEditDialog(game)\"
              class=\"text-sm text-primary hover:underline\"
            >
              Edit
            </button>
          </div>
        </div>
      </div>

      <!-- Add Game Card -->
      <div
        @click=\"openAddDialog\"
        class=\"flex aspect-[3/2] cursor-pointer flex-col items-center justify-center rounded-lg border-2 border-dashed border-muted-foreground/25 hover:border-primary/50\"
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
        <span class=\"text-sm text-muted-foreground\">Add Game</span>
      </div>
    </div>

    <!-- Game Dialog -->
    <GameDialog
      :open=\"showDialog\"
      :mode=\"dialogMode\"
      :initial-data=\"editingGame\"
      @update:open=\"showDialog = $event\"
      @save=\"handleSaveGame\"
    />
  </div>
</template>