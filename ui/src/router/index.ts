import { createRouter, createWebHistory } from 'vue-router';

const routes = [
  {
    path: '/',
    name: 'Home',
    component: () => import('@/pages/Home.vue')
  },
  {
    path: '/movies',
    name: 'Movies',
    component: () => import('@/pages/Movies.vue')
  },
  {
    path: '/series',
    name: 'Series',
    component: () => import('@/pages/Series.vue')
  },
  {
    path: '/games',
    name: 'Games',
    component: () => import('@/pages/Games.vue')
  }
];

const router = createRouter({
  history: createWebHistory(),
  routes,
});

export default router;