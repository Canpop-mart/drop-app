<template>
  <section
    class="space-y-5 rounded-2xl border border-zinc-800 bg-zinc-900/60 p-5 sm:p-6"
  >
    <form class="flex flex-wrap gap-2" @submit.prevent="search">
      <button
        v-if="bpm"
        :ref="focus(openKeyboard)"
        data-coop-host-search
        type="button"
        class="coop-host-action"
        @click="openKeyboard"
      >
        {{ query || "Search games" }}
      </button>
      <template v-else>
        <input
          ref="searchInput"
          data-coop-host-search
          v-model="query"
          aria-label="Game name"
          placeholder="Search games"
          class="min-w-0 flex-1 rounded-lg border-zinc-700 bg-zinc-800 text-sm text-zinc-100"
        />
        <button
          type="submit"
          class="coop-host-action"
          :disabled="searching || !query.trim()"
        >
          Search
        </button>
      </template>
    </form>
    <p v-if="searching" class="text-sm text-zinc-400" role="status">
      Searching…
    </p>
    <div
      v-else-if="searchError"
      role="alert"
      class="flex flex-wrap items-center gap-3 text-sm text-red-300"
    >
      <p>Couldn't search games. {{ searchError }}</p>
      <button
        :ref="focus(search)"
        type="button"
        class="coop-host-action"
        @click="search"
      >
        Retry
      </button>
    </div>
    <ul
      v-else-if="results.length && !selected"
      ref="resultList"
      class="divide-y divide-zinc-800"
      aria-label="Matching games"
    >
      <li v-for="entry in results" :key="entry.id">
        <button
          :ref="focus(() => selectGame(entry.id))"
          type="button"
          class="w-full rounded-lg px-3 py-3 text-left hover:bg-zinc-800"
          @click="selectGame(entry.id)"
        >
          {{ entry.mName }}
        </button>
      </li>
    </ul>
    <p v-else-if="searched && !selected" class="text-sm text-zinc-400">
      No games found.
    </p>

    <div
      v-if="selected"
      ref="details"
      class="space-y-3 border-t border-zinc-800 pt-5"
    >
      <h2 class="font-display text-xl font-semibold">{{ selected.mName }}</h2>
      <p v-if="checking" class="text-sm text-zinc-400" role="status">
        Checking multiplayer support…
      </p>
      <div
        v-else-if="lookupError"
        class="flex flex-wrap items-center gap-3 text-sm text-red-300"
        role="alert"
      >
        <p>Couldn't check multiplayer support. {{ lookupError }}</p>
        <button
          :ref="focus(retryLookup)"
          type="button"
          class="coop-host-action"
          @click="retryLookup"
        >
          Retry
        </button>
      </div>
      <template v-else-if="game">
        <p v-if="modes.includes('OfflineOnly')" class="text-sm text-zinc-300">
          This game is marked offline only.
        </p>
        <template v-else>
          <p v-if="!modes.length" class="text-sm text-zinc-300">
            Multiplayer support hasn't been reviewed. Does this build have LAN
            or direct IP multiplayer?
          </p>
          <p v-if="modes.includes('Lan')" class="text-sm text-zinc-300">
            Friends with their own copy can join using a room code.
          </p>
          <p
            v-if="modes.includes('NativeOnline')"
            class="text-sm text-zinc-300"
          >
            Use the game's online menu to host or invite friends.
          </p>
          <p
            v-if="modes.includes('Couch') && !sharedGame"
            class="text-sm text-zinc-300"
          >
            This game supports local controllers. Shared Play isn't available
            for this build.
          </p>
          <p v-if="sharedGame" class="text-sm text-zinc-300">
            Friends can join your copy with a controller.
          </p>
          <p v-if="lanOption && lanUnavailable" class="text-sm text-amber-200">
            {{ lanUnavailable }}
          </p>
          <div
            v-if="lanOption && statusError"
            class="flex flex-wrap items-center gap-3 text-sm text-amber-200"
            role="alert"
          >
            <p>{{ statusError }}</p>
            <button
              :ref="focus(loadStatus)"
              type="button"
              class="coop-host-action"
              @click="loadStatus"
            >
              Retry
            </button>
          </div>
          <p v-if="lanError" role="alert" class="text-sm text-red-300">
            {{ lanError }}
          </p>
          <div
            v-if="previewError && (modes.includes('Couch') || !modes.length)"
            class="flex flex-wrap items-center gap-3 text-sm text-amber-200"
            role="alert"
          >
            <p>Couldn't check Shared Play. {{ previewError }}</p>
            <button
              :ref="focus(checkPreview)"
              type="button"
              class="coop-host-action"
              @click="checkPreview"
            >
              Retry
            </button>
          </div>
          <div class="flex flex-wrap gap-2">
            <button
              v-if="lanOption && !lanUnavailable && !statusError"
              :ref="focus(hostLan)"
              type="button"
              class="coop-host-primary"
              :disabled="busy"
              @click="hostLan"
            >
              {{
                busy
                  ? "Setting up…"
                  : room || pendingRoom
                    ? "View your room"
                    : modes.length
                      ? "Host a LAN room"
                      : "Yes, try a LAN room"
              }}
            </button>
            <button
              v-if="sharedGame"
              :ref="focus(openShared)"
              type="button"
              class="coop-host-action"
              @click="openShared"
            >
              Set up Shared Play
            </button>
            <button
              v-if="modes.includes('Archipelago')"
              :ref="focus(openMultiworld)"
              type="button"
              class="coop-host-action"
              @click="openMultiworld"
            >
              {{ bpm ? "Open Archipelago" : "Set up a multiworld" }}
            </button>
          </div>
          <p v-if="lanOption && lanHint" class="text-xs text-zinc-400">
            {{ lanHint }}
          </p>
        </template>
      </template>
    </div>
    <BigPictureKeyboard
      v-if="bpm"
      :visible="keyboard"
      :model-value="query"
      placeholder="Game name"
      @update:model-value="query = $event"
      @close="keyboard = false"
      @submit="submitKeyboard"
    />
  </section>
</template>

<script setup lang="ts">
import type { ComponentPublicInstance } from "vue";
import type { Game } from "~/types";
import { useBpFocusableGroup } from "~/composables/bp-focusable";
import { useCoopRoom } from "~/composables/coop-room";
import {
  elevationHint,
  unavailableReason,
} from "~/composables/coop-room-logic";
import {
  useServerApi,
  type FavoriteSearchRow,
} from "~/composables/use-server-api";
import {
  fetchSharedPlayPanel,
  type SharedPlayPanelState,
} from "~/composables/shared-play-panel";

const props = defineProps<{ bpm?: boolean }>();
const emit = defineEmits<{ open: [view: "lan" | "shared" | "archipelago"] }>();
const api = useServerApi();
const {
  room,
  pendingRoom,
  busy,
  status,
  statusError,
  error,
  host,
  loadStatus,
} = useCoopRoom();
const register = useBpFocusableGroup("content");
const focusNav = useFocusNavigation();
const preview = useSharedPlayPreview();
const searchInput = ref<HTMLInputElement>();
const resultList = ref<HTMLElement>();
const details = ref<HTMLElement>();
const query = ref("");
const keyboard = ref(false);
const searching = ref(false);
const searched = ref(false);
const results = ref<FavoriteSearchRow[]>([]);
const searchError = ref("");
const selected = ref<FavoriteSearchRow>();
const game = ref<Game>();
const checking = ref(false);
const lookupError = ref("");
const lanError = ref("");
const previewError = ref("");
const sharedPanel = ref<SharedPlayPanelState>();
let lookup = 0;

const modes = computed(() => game.value?.multiplayerModes ?? []);
const lanOption = computed(
  () => modes.value.includes("Lan") || !modes.value.length,
);
const lanUnavailable = computed(() => unavailableReason(status.value));
const lanHint = computed(() => elevationHint(status.value));
const sharedGame = computed(
  () =>
    !!game.value &&
    sharedPanel.value?.available &&
    sharedPanel.value.canHost &&
    sharedPanel.value.hostGame?.id === game.value.id,
);

function focus(onSelect: () => void) {
  return (el: Element | ComponentPublicInstance | null) => {
    if (props.bpm) register(el, { onSelect });
  };
}

function openKeyboard() {
  keyboard.value = true;
}
function submitKeyboard() {
  keyboard.value = false;
  void search();
}
function openShared() {
  emit("open", "shared");
}
function openMultiworld() {
  emit("open", "archipelago");
}

async function search() {
  const term = query.value.trim();
  if (!term || searching.value || busy.value) return;
  lookup++;
  selected.value = undefined;
  results.value = [];
  searchError.value = "";
  searching.value = true;
  try {
    results.value = (await api.profile.favorites.search(term)).slice(0, 12);
    searched.value = true;
  } catch (failure) {
    searchError.value = String(failure);
  } finally {
    searching.value = false;
    await nextTick();
    if (props.bpm) focusNav.focusElement(resultList.value?.querySelector("button"));
  }
}

async function selectGame(id: string) {
  const entry = results.value.find((item) => item.id === id);
  if (!entry || busy.value) return;
  const request = ++lookup;
  selected.value = entry;
  game.value = undefined;
  lookupError.value = "";
  lanError.value = "";
  checking.value = true;
  try {
    const info = await api.store.game(id);
    if (request === lookup) game.value = info;
  } catch (failure) {
    if (request === lookup) lookupError.value = String(failure);
  } finally {
    if (request === lookup) {
      checking.value = false;
      await nextTick();
      if (props.bpm && request === lookup)
        focusNav.focusElement(details.value?.querySelector("button"));
    }
  }
}

function retryLookup() {
  if (selected.value) void selectGame(selected.value.id);
}

async function hostLan() {
  if (
    !game.value ||
    !lanOption.value ||
    lanUnavailable.value ||
    statusError.value ||
    busy.value
  )
    return;
  if (room.value || pendingRoom.value || (await host(game.value.id)))
    emit("open", "lan");
  else lanError.value = error.value;
}

async function checkPreview() {
  previewError.value = "";
  try {
    sharedPanel.value = await fetchSharedPlayPanel();
  } catch (failure) {
    previewError.value = String(failure);
  }
}

watch(
  preview,
  (available) => {
    if (available) void checkPreview();
  },
  { immediate: true },
);
onMounted(() => {
  void loadStatus();
  if (!props.bpm) searchInput.value?.focus();
});
</script>

<style scoped>
.coop-host-action {
  @apply rounded-lg bg-zinc-800 px-4 py-2 text-sm font-medium text-zinc-100 hover:bg-zinc-700 disabled:opacity-50;
}
.coop-host-primary {
  @apply rounded-lg bg-blue-600 px-4 py-2 text-sm font-semibold text-white hover:bg-blue-500 disabled:opacity-50;
}
</style>
