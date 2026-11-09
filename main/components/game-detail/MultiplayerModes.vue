<template>
  <div v-if="game.type === 'Game'" class="flex flex-wrap items-center gap-2" aria-label="Multiplayer support" role="group">
    <span class="text-sm font-medium text-zinc-300">Multiplayer</span>
    <span
      v-for="label in labels"
      :key="label"
      class="rounded-full border border-zinc-700 bg-zinc-900/85 px-2.5 py-1 text-xs font-medium text-zinc-200"
    >{{ label }}</span>
  </div>
</template>

<script setup lang="ts">
import type { Game, GameMultiplayerMode } from "~/types";

const props = defineProps<{ game: Pick<Game, "type" | "multiplayerModes"> }>();
const modeLabels: Record<GameMultiplayerMode, string> = {
  OfflineOnly: "Offline only",
  NativeOnline: "Online multiplayer",
  Lan: "LAN multiplayer",
  Couch: "Couch multiplayer",
  Archipelago: "Archipelago",
};
const labels = computed(() => {
  const known = (props.game.multiplayerModes ?? []).flatMap((mode) =>
    Object.hasOwn(modeLabels, mode) ? [modeLabels[mode]] : [],
  );
  return known.length ? known : ["Not yet reviewed"];
});
</script>
