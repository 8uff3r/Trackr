<script setup lang="ts">
import { Component, ref, watch } from 'vue';
import { useRoute, useRouter } from 'vue-router';
import MainLayout from './components/layout/MainLayout.vue';
import { useDarkMode } from '@/composables/useDarkMode';

const route = useRoute();
const router = useRouter();
const { isDarkMode } = useDarkMode();

// Navigation items
const navItems: {
  name: string;
  icon: Component;
  path: string;
}[] = [];

// Current active tab
const activeTab = ref('/');

// Watch for route changes
watch(route, (newRoute) => {
  activeTab.value = newRoute.path;
});

// Navigate to a tab
const navigateTo = (path: string) => {
  activeTab.value = path;
  router.push(path);
};
</script>

<template>
  <div id="app" class="flex min-h-screen flex-col select-none" :class="{ dark: isDarkMode }">
    <MainLayout>
      <router-view />
    </MainLayout>

    <!-- Bottom Navigation -->
    <nav class="bg-background border-border fixed right-0 bottom-0 left-0 border-t">
      <div class="flex items-center justify-around py-2">
        <button
          v-for="item in navItems"
          :key="item.path"
          @click="navigateTo(item.path)"
          class="flex w-1/4 flex-col items-center justify-center rounded-lg p-2"
          :class="{
            'text-primary': activeTab === item.path,
            'text-muted-foreground': activeTab !== item.path,
          }"
        >
          <component :is="item.icon" class="h-5 w-5" />
          <span class="mt-1 text-xs">{{ item.name }}</span>
        </button>
      </div>
    </nav>
  </div>
</template>

<style scoped>
/* Add any specific styles for App.vue here if needed */
</style>
