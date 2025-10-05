<script setup lang="ts">
import { useDarkMode } from '@/composables/useDarkMode';
import { Moon, Sun } from 'lucide-vue-next';

const { isDarkMode, toggleDarkMode } = useDarkMode();
</script>

<template>
  <button
    @click="toggleDarkMode"
    class="inline-flex items-center justify-center rounded-md text-sm font-medium transition-colors focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring disabled:pointer-events-none disabled:opacity-50 hover:bg-accent hover:text-accent-foreground h-9 w-9"
    type="button"
    aria-label="Toggle dark mode"
  >
    <Sun v-if="isDarkMode" class="h-5 w-5" />
    <Moon v-else class="h-5 w-5" />
  </button>
</template>