<template>
  <div ref="root" class="mx-auto max-w-5xl">
    <template v-if="mode === 'home'">
      <header class="mb-8">
        <h1
          class="font-display text-4xl font-semibold tracking-tight text-zinc-100"
        >
          Co-op Rooms
        </h1>
        <p class="mt-2 text-sm leading-6 text-zinc-400">
          Host or join a room to play with friends.
        </p>
      </header>

      <section
        class="mb-6 flex flex-wrap items-center justify-between gap-5 rounded-2xl border border-zinc-800 bg-zinc-900/60 p-5 sm:p-6"
      >
        <div class="flex items-center gap-4">
          <span
            class="grid size-12 shrink-0 place-items-center rounded-xl bg-purple-500/10 text-purple-400"
          >
            <UserGroupIcon class="size-6" />
          </span>
          <div>
            <h2 class="font-display text-xl font-semibold">
              Play with friends
            </h2>
            <p class="mt-1 text-sm text-zinc-400">
              {{
                lanState
                  ? "You have a room to return to."
                  : "Pick a game to host, or join with a room code."
              }}
            </p>
          </div>
        </div>
        <div class="flex flex-wrap gap-2">
          <button
            :ref="(el) => bpm && register(el, { onSelect: openHost })"
            data-coop-destination="host"
            type="button"
            class="rounded-lg bg-blue-600 px-4 py-2.5 text-sm font-semibold text-white hover:bg-blue-500 focus-visible:outline focus-visible:outline-2 focus-visible:outline-offset-4 focus-visible:outline-blue-400"
            @click="openHost"
          >
            Host a game
          </button>
          <button
            :ref="(el) => bpm && register(el, { onSelect: openLan })"
            data-coop-destination="lan"
            type="button"
            class="rounded-lg bg-zinc-800 px-4 py-2.5 text-sm font-semibold hover:bg-zinc-700 focus-visible:outline focus-visible:outline-2 focus-visible:outline-blue-400"
            @click="openLan"
          >
            {{
              lanState === "active"
                ? "Return to room"
                : lanState === "rejoin"
                  ? "View your room"
                  : "Join with a code"
            }}
          </button>
        </div>
      </section>

      <div class="space-y-4">
        <SharedPlayPanel
          v-if="sharedPreview"
          :bpm="bpm"
          lobby
          @resume="open('shared')"
        />
        <CoopOpenRooms :bpm="bpm" @joined="openLan" />
        <button
          :ref="(el) => bpm && register(el, { onSelect: openMultiworld })"
          data-coop-destination="archipelago"
          type="button"
          class="inline-flex items-center gap-2 rounded-lg px-3 py-2 text-sm font-medium text-zinc-400 hover:bg-zinc-800 hover:text-zinc-100 focus-visible:outline focus-visible:outline-2 focus-visible:outline-blue-400"
          @click="openMultiworld"
        >
          <PuzzlePieceIcon class="size-4" />
          Set up or join an Archipelago multiworld
        </button>
      </div>
    </template>

    <template v-else>
      <header class="mb-7 border-b border-zinc-800 pb-5">
        <button
          :ref="(el) => bpm && register(el, { onSelect: () => open('home') })"
          data-coop-back
          type="button"
          class="mb-4 inline-flex min-h-9 items-center gap-2 rounded-md px-2 text-sm font-medium text-zinc-400 hover:bg-zinc-800/60 hover:text-zinc-100 focus-visible:outline focus-visible:outline-2 focus-visible:outline-blue-400"
          @click="open('home')"
        >
          <ArrowLeftIcon class="size-4" />
          Co-op Rooms
        </button>
        <h1
          class="font-display text-3xl font-semibold tracking-tight text-zinc-100"
        >
          {{ coopRoomModes[mode].title }}
        </h1>
        <p class="mt-2 text-sm leading-6 text-zinc-400">
          {{ coopRoomModes[mode].description }}
        </p>
      </header>
      <CoopHostGame v-if="mode === 'host'" :bpm="bpm" @open="open" />
      <slot v-else />
    </template>
  </div>
</template>

<script setup lang="ts">
import {
  ArrowLeftIcon,
  PuzzlePieceIcon,
  UserGroupIcon,
} from "@heroicons/vue/24/outline";
import { useBpFocusableGroup } from "~/composables/bp-focusable";
import { coopRoomModes, type CoopRoomView } from "~/composables/coop-room-mode";

const props = defineProps<{
  bpm?: boolean;
  sharedPreview?: boolean | null;
  lanState?: "active" | "rejoin";
}>();
const mode = defineModel<CoopRoomView>({ required: true });
const root = ref<HTMLElement>();
const register = useBpFocusableGroup("content");
const focusNav = useFocusNavigation();

function open(view: CoopRoomView) {
  mode.value = view;
}

function openHost() {
  open("host");
}
function openLan() {
  open("lan");
}
function openMultiworld() {
  open("archipelago");
}

watch(mode, async (view, previous) => {
  await nextTick();
  if (mode.value !== view) return;
  const selector =
    view === "home"
      ? '[data-coop-destination="' + previous + '"]'
      : view === "host"
        ? "[data-coop-host-search]"
        : view === "lan"
          ? "[data-coop-join-code]"
          : "[data-coop-back]";
  const target =
    root.value?.querySelector<HTMLElement>(selector) ??
    root.value?.querySelector<HTMLElement>("[data-coop-back]") ??
    root.value?.querySelector<HTMLElement>("[data-coop-destination=host]");
  if (props.bpm) focusNav.focusElement(target);
  else target?.focus({ preventScroll: true });
});
</script>
