<template>
  <section
    class="rounded-2xl border border-zinc-800 bg-zinc-900/60 p-5 sm:p-6"
    aria-labelledby="coop-open-rooms"
  >
    <div class="mb-4 flex items-center justify-between gap-3">
      <h2 id="coop-open-rooms" class="font-display text-xl font-semibold">
        Available rooms
      </h2>
      <button
        :ref="focus(browse)"
        type="button"
        :disabled="browsing"
        class="coop-room-action"
        @click="browse"
      >
        {{ browsing ? "Refreshing…" : browseError ? "Retry" : "Refresh" }}
      </button>
    </div>
    <p
      v-if="browseError"
      role="alert"
      class="mb-3 rounded-lg border border-amber-500/20 bg-amber-500/5 p-3 text-sm text-zinc-300"
    >
      <strong class="block text-amber-200"
        >Couldn't refresh available rooms</strong
      >
      {{ browseError }}
    </p>
    <p v-if="joinError" role="alert" class="mb-3 text-sm text-red-300">
      {{ joinError }}
    </p>
    <ul v-if="browsable.length" class="divide-y divide-zinc-800">
      <li
        v-for="entry in browsable"
        :key="entry.roomId"
        class="flex items-center justify-between gap-3 py-3"
      >
        <div class="min-w-0">
          <p class="truncate font-medium">
            {{ entry.gameName || entry.name || "Co-op room" }}
          </p>
          <p class="truncate text-sm text-zinc-400">
            {{ entry.hostName }} · {{ entry.memberCount }}
            {{ entry.memberCount === 1 ? "player" : "players" }}
          </p>
        </div>
        <button
          :ref="focus(() => joinRoom(entry.roomId))"
          type="button"
          :disabled="
            busy ||
            (!!room && room.roomId !== entry.roomId) ||
            (!!pendingRoom && pendingRoom.roomId !== entry.roomId)
          "
          class="coop-room-action"
          @click="joinRoom(entry.roomId)"
        >
          {{
            room?.roomId === entry.roomId ||
            pendingRoom?.roomId === entry.roomId ||
            entry.isSelf
              ? "View room"
              : "Join"
          }}
        </button>
      </li>
    </ul>
    <p v-else-if="browsing" class="text-sm text-zinc-400">Looking for rooms…</p>
    <p v-else-if="browseLoaded && !browseError" class="text-sm text-zinc-400">
      No open rooms right now.
    </p>
  </section>
</template>

<script setup lang="ts">
import type { ComponentPublicInstance } from "vue";
import { useBpFocusableGroup } from "~/composables/bp-focusable";
import { useCoopRoom } from "~/composables/coop-room";

const props = defineProps<{ bpm?: boolean }>();
const emit = defineEmits<{ joined: [] }>();
const {
  room,
  pendingRoom,
  browsable,
  browsing,
  browseLoaded,
  browseError,
  busy,
  error,
  browse,
  join,
} = useCoopRoom();
const register = useBpFocusableGroup("content");
const joinError = ref("");

function focus(onSelect: () => void) {
  return (el: Element | ComponentPublicInstance | null) => {
    if (props.bpm) register(el, { onSelect });
  };
}

async function joinRoom(id: string) {
  const entry = browsable.value.find((item) => item.roomId === id);
  if (!entry || busy.value) return;
  const current = room.value ?? pendingRoom.value;
  if (current && current.roomId !== entry.roomId) return;
  if (current || entry.isSelf) {
    emit("joined");
    return;
  }
  joinError.value = "";
  if (await join(entry.shortCode)) emit("joined");
  else joinError.value = error.value;
}

onMounted(browse);
</script>

<style scoped>
.coop-room-action {
  @apply shrink-0 rounded-lg bg-zinc-800 px-3 py-2 text-sm font-medium text-zinc-100 hover:bg-zinc-700 disabled:opacity-50;
}
</style>
