<template>
  <section
    v-if="
      !lobby ||
      invites.length ||
      panel?.hosting ||
      panel?.receiving ||
      canOpenStaged ||
      error ||
      panel?.error
    "
    class="space-y-5 rounded-xl border border-zinc-800 bg-zinc-900/50 p-5"
  >
    <p v-if="error || panel?.error" role="alert" class="text-sm text-red-300">
      {{ error || panel?.error }}
    </p>
    <button
      v-if="error"
      :ref="focus(refresh)"
      class="shared-play-button"
      @click="refresh"
    >
      Retry
    </button>
    <template v-if="!lobby">
      <p v-if="!panel && !error" class="text-sm text-zinc-400">
        Checking Shared Play…
      </p>
      <p v-else-if="panel && !panel.available" class="text-sm text-zinc-400">
        Shared Play is unavailable on this app or server.
      </p>
      <template v-else-if="panel">
        <div v-if="panel.hosting" class="space-y-3">
          <h2 class="text-lg font-semibold">
            Hosting {{ panel.hostGame?.mName ?? "Monopoly Streets" }}
          </h2>
          <div class="flex flex-wrap items-center gap-2">
            <button
              v-if="bpm"
              :ref="focus(() => (keyboard = 'username'))"
              class="shared-play-button"
              @click="keyboard = 'username'"
            >
              {{ username || "Enter a Drop username" }}
            </button>
            <input
              v-else
              v-model="username"
              class="shared-play-field"
              maxlength="128"
              aria-label="Drop username"
              placeholder="Drop username"
              @keydown.enter="invite"
            />
            <button
              :ref="focus(invite)"
              class="shared-play-button"
              :disabled="busy || !username.trim()"
              @click="invite"
            >
              Send invite
            </button>
          </div>
          <p v-if="!panel.guests.length" class="text-sm text-zinc-400">
            No guests yet.
          </p>
          <div
            v-for="guest in panel.guests"
            :key="guest.id"
            class="flex flex-wrap items-center justify-between gap-2"
          >
            <div>
              <p>{{ guest.name }}</p>
              <p class="text-sm text-zinc-400">{{ guestStatus(guest) }}</p>
            </div>
            <button
              :ref="focus(() => remove(guest.id))"
              :data-shared-play-guest="guest.id"
              class="shared-play-button"
              :disabled="busy"
              @click="remove(guest.id)"
            >
              {{
                guest.status === "Invited" ? "Cancel invite" : "Remove guest"
              }}
            </button>
          </div>
          <button
            :ref="focus(stop)"
            data-shared-play-stop
            class="shared-play-button"
            :disabled="busy"
            @click="stop"
          >
            Stop sharing
          </button>
        </div>
        <div v-else-if="panel.receiving" class="space-y-3">
          <p>Shared Play receiver is open.</p>
          <button
            :ref="focus(stop)"
            class="shared-play-button"
            :disabled="busy"
            @click="stop"
          >
            Leave session
          </button>
        </div>
        <div v-else class="space-y-5">
          <div class="space-y-3">
            <h2 class="text-lg font-semibold">Host a game</h2>
            <p v-if="!panel.hostGame" class="text-sm text-zinc-400">
              Monopoly Streets is unavailable on this server.
            </p>
            <p v-else-if="!panel.canHost" class="text-sm text-zinc-400">
              The Monopoly Streets test build is missing on this PC.
            </p>
            <template v-else>
              <p class="text-sm text-zinc-400">
                Enter the address your guests can reach. Use 127.0.0.1 for a
                test on this PC.
              </p>
              <div class="flex flex-wrap gap-2">
                <button
                  v-if="bpm"
                  :ref="focus(() => (keyboard = 'address'))"
                  class="shared-play-button"
                  @click="keyboard = 'address'"
                >
                  {{ address || "Enter host address" }}
                </button>
                <input
                  v-else
                  v-model="address"
                  class="shared-play-field"
                  maxlength="15"
                  aria-label="Host IPv4 address"
                  placeholder="Host IPv4 address"
                  @keydown.enter="host"
                />
                <button
                  :ref="focus(host)"
                  class="shared-play-button"
                  :disabled="busy || !address.trim()"
                  @click="host"
                >
                  Host {{ panel.hostGame.mName }}
                </button>
              </div>
            </template>
          </div>
        </div>
      </template>
    </template>
    <button
      v-if="lobby && (panel?.hosting || panel?.receiving || canOpenStaged)"
      :ref="focus(resume)"
      type="button"
      class="shared-play-button"
      @click="resume"
    >
      {{
        panel?.hosting || panel?.receiving
          ? "Return to shared game"
          : "Open Shared Play preview"
      }}
    </button>
    <div
      v-if="
        panel?.available &&
        (lobby ? invites.length : !panel.hosting && !panel.receiving)
      "
      class="space-y-3"
    >
      <h2 class="text-lg font-semibold">Invitations</h2>
      <p v-if="!invites.length" class="text-sm text-zinc-400">
        No invitations.
      </p>
      <p v-else-if="!panel.canJoin" class="text-sm text-zinc-400">
        The Streets receiver is missing on this PC.
      </p>
      <div
        v-for="invite in invites"
        :key="invite.id"
        class="flex flex-wrap items-center justify-between gap-2"
      >
        <p>{{ invite.hostName }} invited you to play {{ invite.gameName }}.</p>
        <div class="flex gap-2">
          <button
            :ref="focus(() => respond(invite.id, 'join'))"
            class="shared-play-button"
            :disabled="busy || !panel.canJoin"
            @click="respond(invite.id, 'join')"
          >
            Join
          </button>
          <button
            :ref="focus(() => respond(invite.id, 'decline'))"
            class="shared-play-button"
            :disabled="busy"
            @click="respond(invite.id, 'decline')"
          >
            Decline
          </button>
        </div>
      </div>
    </div>
    <BigPictureKeyboard
      v-if="bpm && !lobby"
      :visible="keyboard !== null"
      :model-value="keyboard === 'address' ? address : username"
      :placeholder="
        keyboard === 'address' ? 'Host IPv4 address' : 'Drop username'
      "
      @update:model-value="updateKeyboard"
      @submit="keyboard = null"
      @close="keyboard = null"
    />
  </section>
</template>

<script setup lang="ts">
import { invoke } from "@tauri-apps/api/core";
import type { ComponentPublicInstance } from "vue";
import BigPictureKeyboard from "~/components/bigpicture/BigPictureKeyboard.vue";
import { useBpFocusableGroup } from "~/composables/bp-focusable";
import { useFocusNavigation } from "~/composables/focus-navigation";
import {
  fetchSharedPlayPanel,
  type SharedPlayPanelState,
} from "~/composables/shared-play-panel";

const props = defineProps<{ bpm?: boolean; lobby?: boolean }>();
const emit = defineEmits<{ resume: [] }>();
const panel = ref<SharedPlayPanelState | null>(null);
const canOpenStaged = computed(
  () =>
    panel.value?.available &&
    panel.value.canHost &&
    panel.value.hostGame?.id === null,
);
const invites = computed(
  () =>
    panel.value?.invitations.filter((invite) => invite.status === "Invited") ??
    [],
);
const address = ref("127.0.0.1");
const username = ref("");
const busy = ref(false);
const error = ref("");
const keyboard = ref<"address" | "username" | null>(null);
const register = useBpFocusableGroup("content");
const focusNav = useFocusNavigation();
let poll: ReturnType<typeof setInterval> | undefined;
let loading = false;
let disposed = false;

function focus(action: () => void) {
  return (element: Element | ComponentPublicInstance | null) => {
    if (props.bpm) register(element, { onSelect: action });
  };
}

async function refresh() {
  if (loading || disposed) return;
  loading = true;
  const focusedGuest = props.bpm
    ? document.querySelector<HTMLElement>("[data-shared-play-guest].bp-focused")
        ?.dataset.sharedPlayGuest
    : undefined;
  try {
    const next = await fetchSharedPlayPanel();
    if (disposed) return;
    if (!panel.value || error.value === loadError) error.value = "";
    panel.value = next;
    if (
      focusedGuest &&
      !next.guests.some((guest) => guest.id === focusedGuest)
    ) {
      await nextTick();
      const fallback = document.querySelector<HTMLElement>(
        "[data-shared-play-stop]",
      );
      if (fallback) focusNav.focusElement(fallback);
    }
  } catch (failure) {
    if (!disposed) error.value = loadError = String(failure);
  } finally {
    loading = false;
  }
}
let loadError = "";

async function run(command: string, args?: Record<string, unknown>) {
  if (busy.value) return false;
  busy.value = true;
  error.value = "";
  try {
    await invoke(command, args);
    await refresh();
    return true;
  } catch (failure) {
    error.value = String(failure);
    return false;
  } finally {
    busy.value = false;
  }
}

function host() {
  const current = panel.value;
  if (current?.hostGame && current.canHost && address.value.trim()) {
    void run("shared_play_host", {
      gameId: current.hostGame.id,
      address: address.value.trim(),
    });
  }
}

async function invite() {
  const value = username.value.trim();
  if (value && (await run("shared_play_invite", { username: value })))
    username.value = "";
}

function remove(id: string) {
  if (panel.value?.guests.some((guest) => guest.id === id))
    void run("shared_play_remove", { guestId: id });
}

function resume() {
  emit("resume");
}

async function respond(id: string, action: "join" | "decline") {
  const invite = invites.value.find((item) => item.id === id);
  if (!invite || (action === "join" && !panel.value?.canJoin)) return;
  const ok = await run(
    action === "join" ? "shared_play_join" : "shared_play_decline",
    { sessionId: invite.sessionId },
  );
  if (ok && props.lobby && action === "join") resume();
}

function stop() {
  void run("shared_play_stop");
}

function guestStatus(guest: SharedPlayPanelState["guests"][number]) {
  if (guest.status === "Invited") return "Invited";
  if (guest.status === "Accepted")
    return `Joining as player ${(guest.seat ?? 0) + 1}`;
  return `Player ${(guest.seat ?? 0) + 1}`;
}

function updateKeyboard(value: string) {
  if (keyboard.value === "address") address.value = value.slice(0, 15);
  if (keyboard.value === "username") username.value = value.slice(0, 128);
}

onMounted(() => {
  void refresh();
  poll = setInterval(() => {
    if (!busy.value) void refresh();
  }, 3_000);
});
onUnmounted(() => {
  disposed = true;
  clearInterval(poll);
});
</script>

<style scoped>
.shared-play-button,
.shared-play-field {
  border: 1px solid #3f3f46;
  border-radius: 0.5rem;
  padding: 0.5rem 0.75rem;
  background: #18181b;
}
.shared-play-button:disabled {
  opacity: 0.45;
}
.shared-play-button:hover:not(:disabled),
.shared-play-button.bp-focused {
  border-color: var(--bpm-accent, #60a5fa);
}
</style>
