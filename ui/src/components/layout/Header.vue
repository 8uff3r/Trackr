<script setup lang="ts">
import DarkModeToggle from '@/components/ui/DarkModeToggle.vue';
</script>

<template>
  <header class="bg-background border-border sticky top-0 z-10 border-b">
    <div class="container flex h-14 items-center justify-between px-4">
      <div class="flex items-center">
        <h1 class="text-xl font-bold">Trackr</h1>
      </div>
      <div class="flex items-center gap-2">
        <DarkModeToggle />
      </div>
    </div>
  </header>
</template>