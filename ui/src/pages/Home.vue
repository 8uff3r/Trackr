<template>
  <div class="container mx-auto px-4 py-8">
    <div class="grid grid-cols-1 gap-6 md:grid-cols-3">
      <!-- Movies Card -->
      <div class="rounded-lg border bg-card p-6 shadow-sm">
        <div class="mb-4 flex items-center">
          <div class="mr-3 rounded-lg bg-primary/10 p-2">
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
              class="h-6 w-6 text-primary"
            >
              <rect width="18" height="18" x="3" y="3" rx="2" />
              <path d="M7 3v18" />
              <path d="M3 7.5h4" />
              <path d="M3 12h18" />
              <path d="M3 16.5h4" />
              <path d="M17 3v18" />
              <path d="M17 7.5h4" />
              <path d="M17 16.5h4" />
            </svg>
          </div>
          <h2 class="text-xl font-semibold">Movies</h2>
        </div>
        <p class="mb-4 text-muted-foreground">
          Track the movies you've watched and want to watch
        </p>
        <router-link
          to="/movies"
          class="inline-flex items-center text-primary hover:underline"
        >
          View Movies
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
            class="ml-1 h-4 w-4"
          >
            <path d="m9 18 6-6-6-6" />
          </svg>
        </router-link>
      </div>

      <!-- Series Card -->
      <div class="rounded-lg border bg-card p-6 shadow-sm">
        <div class="mb-4 flex items-center">
          <div class="mr-3 rounded-lg bg-primary/10 p-2">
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
              class="h-6 w-6 text-primary"
            >
              <path d="M2 3h6a4 4 0 0 1 4 4v14a3 3 0 0 0-3-3H2z" />
              <path d="M22 3h-6a4 4 0 0 0-4 4v14a3 3 0 0 1 3-3h7z" />
            </svg>
          </div>
          <h2 class="text-xl font-semibold">Series</h2>
        </div>
        <p class="mb-4 text-muted-foreground">
          Track your TV series progress and episodes
        </p>
        <router-link
          to="/series"
          class="inline-flex items-center text-primary hover:underline"
        >
          View Series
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
            class="ml-1 h-4 w-4"
          >
            <path d="m9 18 6-6-6-6" />
          </svg>
        </router-link>
      </div>

      <!-- Games Card -->
      <div class="rounded-lg border bg-card p-6 shadow-sm">
        <div class="mb-4 flex items-center">
          <div class="mr-3 rounded-lg bg-primary/10 p-2">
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
              class="h-6 w-6 text-primary"
            >
              <rect width="18" height="18" x="3" y="3" rx="2" />
              <path d="M3 9h18" />
              <path d="M9 21V9" />
            </svg>
          </div>
          <h2 class="text-xl font-semibold">Games</h2>
        </div>
        <p class="mb-4 text-muted-foreground">
          Track your games and completion progress
        </p>
        <router-link
          to="/games"
          class="inline-flex items-center text-primary hover:underline"
        >
          View Games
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
            class="ml-1 h-4 w-4"
          >
            <path d="m9 18 6-6-6-6" />
          </svg>
        </router-link>
      </div>
    </div>

    <div class="mt-12">
      <h2 class="mb-6 text-2xl font-bold">Recently Tracked</h2>
      <div class="rounded-lg border bg-card p-6">
        <p class="text-muted-foreground">
          Your recently tracked items will appear here
        </p>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
// Home page component for the tracker app
</script>