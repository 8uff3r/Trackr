<script setup lang="ts">
import { ref, onMounted, onUnmounted } from 'vue';
import { useRoute, useRouter } from 'vue-router';
import MainLayout from './components/layout/MainLayout.vue';
import { useDarkMode } from '@/composables/useDarkMode';
import { Home, Clapperboard, Tv, Gamepad2 } from 'lucide-vue-next';

const route = useRoute();
const router = useRouter();
const { isDarkMode } = useDarkMode();
const isDesktop = ref(false);

// Navigation items
const navItems: {
  name: string;
  icon: any;
  path: string;
}[] = [
  {
    name: 'Home',
    icon: Home,
    path: '/'
  },
  {
    name: 'Movies',
    icon: Clapperboard,
    path: '/movies'
  },
  {
    name: 'Series',
    icon: Tv,
    path: '/series'
  },
  {
    name: 'Games',
    icon: Gamepad2,
    path: '/games'
  }
];

// Current active tab
const activeTab = ref('/');

// Check if we're on desktop
const checkScreenSize = () => {
  isDesktop.value = window.innerWidth >= 768;
};

// Navigate to a tab
const navigateTo = (path: string) => {
  activeTab.value = path;
  router.push(path);
};

// Watch for route changes
// Watch for route changes
const updateActiveTab = () => {
  activeTab.value = route.path;
};

onMounted(() => {
  checkScreenSize();
  updateActiveTab();
  window.addEventListener('resize', checkScreenSize);
});

onUnmounted(() => {
  window.removeEventListener('resize', checkScreenSize);
});
</script>

<template>
  <div id="app" class="flex min-h-screen flex-col select-none" :class="{ dark: isDarkMode }">
    <MainLayout>
      <router-view />
    </MainLayout>

    <!-- Bottom Navigation (Mobile only) -->
    <nav
      v-if="!isDesktop"
      class="bg-background border-border fixed right-0 bottom-0 left-0 border-t"
    >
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