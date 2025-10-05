<script setup lang="ts">
import { ref, onMounted, onUnmounted } from 'vue';
import { Home, Clapperboard, Tv, Gamepad2 } from 'lucide-vue-next';
import { useRoute, useRouter } from 'vue-router';
import Header from './Header.vue';

const route = useRoute();
const router = useRouter();
const isDesktop = ref(false);

// Navigation items
const navItems = [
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

// Check if we're on desktop
const checkScreenSize = () => {
  isDesktop.value = window.innerWidth >= 768;
};

// Navigate to a route
const navigateTo = (path: string) => {
  router.push(path);
};

onMounted(() => {
  checkScreenSize();
  window.addEventListener('resize', checkScreenSize);
});

onUnmounted(() => {
  window.removeEventListener('resize', checkScreenSize);
});
</script>

<template>
  <div class="flex min-h-screen flex-col">
    <!-- Header -->
    <Header />

    <div class="flex flex-1">
      <!-- Desktop Sidebar -->
      <aside
        v-if="isDesktop"
        class="bg-background border-border w-64 border-r"
      >
        <nav class="space-y-1 px-3 pt-4">
          <button
            v-for="item in navItems"
            :key="item.path"
            @click="navigateTo(item.path)"
            class="flex w-full items-center rounded-lg px-3 py-2 text-left"
            :class="{
              'bg-primary text-primary-foreground': route.path === item.path,
              'text-muted-foreground hover:bg-muted': route.path !== item.path,
            }"
          >
            <component :is="item.icon" class="mr-3 h-5 w-5" />
            {{ item.name }}
          </button>
        </nav>
      </aside>

      <!-- Main content -->
      <main class="flex-1">
        <slot />
      </main>
    </div>
  </div>
</template>