<template>
  <div
    class="px-8 py-8"
    :style="{
      backgroundColor: 'var(--bpm-bg)',
      color: 'var(--bpm-text)',
      minHeight: '100%',
    }"
  >
    <CoopRoomHub v-model="mode" :shared-preview="devPreview" :lan-state="room ? 'active' : pendingRoom ? 'rejoin' : undefined" bpm>
      <p v-if="mode === 'archipelago'" class="mb-4 text-sm text-zinc-400">
        Start a multiworld and upload YAML files from the desktop layout.
      </p>
      <BigPictureArchipelago v-if="mode === 'archipelago'" />
      <template v-else-if="mode === 'shared'">
        <SharedPlayPanel v-if="devPreview" bpm />
        <p v-else class="rounded-xl border border-zinc-800 bg-zinc-900/50 p-5 text-sm text-zinc-300">
          {{ devPreview === null ? "Checking Shared Play…" : "Shared Play is currently a Windows development preview for Monopoly Streets." }}
        </p>
      </template>

      <template v-else-if="mode === 'lan'">
      <div
        v-if="error"
        class="mb-4 px-4 py-3 rounded-lg bg-red-900/30 border border-red-500/30 text-red-200 text-sm"
      >
        {{ error }}
      </div>

      <!--
        Restart recovery: the server says we're still in a room. A plain row of
        focusable buttons, not a modal, so there's no input lock to leak.
      -->
      <div
        v-if="pendingRoom && !room"
        class="mb-4 flex flex-wrap items-center gap-3 rounded-lg bg-blue-900/20 border border-blue-500/30 px-4 py-3"
      >
        <span class="text-sm text-blue-100 flex-1 min-w-0">
          You're still in a co-op room{{
            pendingRoom.gameName ? ` for ${pendingRoom.gameName}` : ""
          }}
          ({{ formatRoomCode(pendingRoom.shortCode) }}).
        </span>
        <button
          :ref="(el: any) => registerAction(el, { onSelect: onRejoin })"
          :disabled="busy"
          class="px-3 py-1.5 rounded-md text-sm font-medium bg-blue-600 text-white hover:bg-blue-500 disabled:opacity-50"
          @click="onRejoin"
        >
          {{ busy ? "Rejoining…" : "Rejoin" }}
        </button>
        <button
          :ref="(el: any) => registerAction(el, { onSelect: leavePending })"
          :disabled="busy"
          class="px-3 py-1.5 rounded-md text-sm font-medium bg-zinc-700 text-zinc-200 hover:bg-zinc-600 disabled:opacity-50"
          @click="leavePending"
        >
          {{ pendingRoom.isHost ? "End it" : "Leave" }}
        </button>
      </div>
      <div
        v-else-if="pendingError && !room"
        class="mb-4 flex flex-wrap items-center gap-3 rounded-lg bg-zinc-900/60 px-4 py-3 text-sm text-zinc-400"
      >
        <span class="flex-1 min-w-0">
          Couldn't check whether you're still in a room: {{ pendingError }}
        </span>
        <button
          :ref="(el: any) => registerAction(el, { onSelect: checkMine })"
          class="px-3 py-1.5 rounded-md text-sm font-medium bg-zinc-700 text-zinc-200 hover:bg-zinc-600"
          @click="checkMine"
        >
          Retry
        </button>
      </div>

      <!-- The room ended underneath us (host ended it, it expired) -->
      <div
        v-if="sessionEnded"
        class="rounded-xl bg-zinc-900/60 border border-zinc-700 p-6 text-center"
      >
        <p class="text-lg font-medium text-zinc-200 mb-1">Session ended</p>
        <p class="text-sm text-zinc-500 mb-4">
          The room has ended. You can host or join another anytime.
        </p>
        <button
          :ref="(el: any) => registerAction(el, { onSelect: dismissSessionEnded })"
          class="px-5 py-2.5 rounded-lg text-sm font-medium bg-zinc-700 text-zinc-100 hover:bg-zinc-600"
          @click="dismissSessionEnded"
        >
          OK
        </button>
      </div>

      <div
        v-else-if="!room && unavailable"
        class="px-4 py-3 rounded-lg bg-amber-900/20 border border-amber-500/30 text-amber-200 text-sm"
      >
        {{ unavailable }}
      </div>
      <div
        v-else-if="!room && statusError"
        class="flex flex-wrap items-center gap-3 px-4 py-3 rounded-lg bg-red-900/30 border border-red-500/30 text-red-200 text-sm"
      >
        <span class="flex-1 min-w-0">
          Couldn't check ZeroTier on this device: {{ statusError }}
        </span>
        <button
          :ref="(el: any) => registerAction(el, { onSelect: loadStatus })"
          class="px-3 py-1.5 rounded-md text-sm font-medium bg-zinc-700 text-zinc-100 hover:bg-zinc-600"
          @click="loadStatus"
        >
          Retry
        </button>
      </div>

      <!-- In a room -->
      <div v-else-if="room" class="space-y-5">
        <div class="rounded-xl bg-zinc-900/60 p-6">
          <p class="text-xs uppercase tracking-wide text-zinc-500 mb-2">
            {{ isHost ? "Room code (share with friends)" : "Room code" }}
          </p>
          <button
            :ref="(el: any) => { els.code = el; registerAction(el, { onSelect: copyCode }); }"
            class="group inline-flex items-center gap-3"
            @click="copyCode"
          >
            <span
              class="text-3xl font-mono font-bold tracking-widest text-blue-300"
            >
              {{ displayCode || "…" }}
            </span>
            <span
              class="text-xs font-medium"
              :class="codeCopied ? 'text-green-400' : 'text-zinc-500 group-hover:text-zinc-300'"
            >
              {{ codeCopied ? "✓ Copied!" : "Copy" }}
            </span>
          </button>
          <p v-if="roomGameName || room.name" class="text-sm text-zinc-400 mt-2">
            {{ roomGameName || room.name }}
          </p>
        </div>

        <div>
          <p class="text-sm font-medium text-zinc-400 mb-2">In this room</p>
          <div class="space-y-2">
            <div
              v-for="m in members"
              :key="m.clientId"
              class="flex items-center justify-between rounded-lg bg-zinc-900/40 px-4 py-3"
            >
              <span class="text-zinc-200">{{ m.clientName }}</span>
              <span
                v-if="m.isHost"
                class="text-xs px-2 py-0.5 rounded bg-blue-600/20 text-blue-300"
              >
                Host
              </span>
            </div>
            <p v-if="members.length === 0" class="text-sm text-zinc-600 px-1">
              Waiting for the member list…
            </p>
          </div>
        </div>

        <!-- Leave (with confirmation) -->
        <div v-if="!confirmingLeave">
          <button
            :ref="(el: any) => registerAction(el, { onSelect: () => (confirmingLeave = true) })"
            :disabled="busy"
            class="px-5 py-2.5 rounded-lg text-sm font-medium bg-red-900/40 text-red-200 hover:bg-red-900/60 disabled:opacity-50"
            @click="confirmingLeave = true"
          >
            {{ isHost ? "End session" : "Leave room" }}
          </button>
        </div>
        <div
          v-else
          class="flex items-center gap-3 rounded-lg bg-zinc-900/60 px-4 py-3 flex-wrap"
        >
          <span class="text-sm text-zinc-300">
            {{ isHost ? "End the session for everyone?" : "Leave this room?" }}
          </span>
          <div class="flex gap-2 ml-auto">
            <button
              :ref="(el: any) => registerAction(el, { onSelect: doLeave })"
              :disabled="busy"
              class="px-3 py-1.5 rounded-md text-sm font-medium bg-red-700 text-white hover:bg-red-600 disabled:opacity-50"
              @click="doLeave"
            >
              {{ isHost ? "End it" : "Leave" }}
            </button>
            <button
              :ref="(el: any) => registerAction(el, { onSelect: () => (confirmingLeave = false) })"
              class="px-3 py-1.5 rounded-md text-sm font-medium bg-zinc-700 text-zinc-200 hover:bg-zinc-600"
              @click="confirmingLeave = false"
            >
              Cancel
            </button>
          </div>
        </div>

        <!-- Connect address — what every player enters in the game's join-by-IP -->
        <div class="rounded-xl bg-zinc-900/60 p-5">
          <p class="text-xs uppercase tracking-wide text-zinc-500 mb-2">
            Connect address
          </p>
          <button
            v-if="hostIp"
            :ref="(el: any) => registerAction(el, { onSelect: copyHostIp })"
            class="group inline-flex items-center gap-3"
            @click="copyHostIp"
          >
            <span class="text-xl font-mono font-bold text-blue-300">{{
              hostIp
            }}</span>
            <span
              class="text-xs font-medium"
              :class="hostIpCopied ? 'text-green-400' : 'text-zinc-500 group-hover:text-zinc-300'"
            >
              {{ hostIpCopied ? "✓ Copied!" : "Copy" }}
            </span>
          </button>
          <p v-else class="text-sm text-zinc-500">Waiting for the host's address…</p>
          <p class="text-xs text-zinc-600 mt-2">
            If the game lists LAN games, the host should show up there. If it
            doesn't, choose join by IP or direct connect in the game and enter
            this address.
          </p>
        </div>
      </div>

      <div v-else class="space-y-4">
        <div class="rounded-xl bg-zinc-900/60 p-6">
          <h2 class="text-lg font-medium text-zinc-200 mb-1">Join a room</h2>
          <p class="text-sm text-zinc-400 mb-4">
            Enter the code a friend shared with you.
          </p>
          <div class="flex items-center gap-3">
            <button
              :ref="(el: any) => registerAction(el, { onSelect: () => (showKeyboard = true) })"
              data-coop-join-code
              aria-label="Room code"
              class="flex-1 px-4 py-2.5 rounded-lg bg-zinc-800 text-left text-lg font-mono tracking-widest uppercase hover:ring-2 hover:ring-blue-500/50"
              @click="showKeyboard = true"
            >
              <span v-if="joinCode" class="text-zinc-100">{{ joinCode }}</span>
              <span v-else class="text-zinc-600">ABC-123</span>
            </button>
            <button
              :ref="(el: any) => registerAction(el, { onSelect: onJoin })"
              :disabled="busy || joinCode.trim().length === 0"
              class="px-5 py-2.5 rounded-lg text-sm font-medium bg-zinc-700 text-zinc-100 hover:bg-zinc-600 disabled:opacity-50"
              @click="onJoin"
            >
              {{ busy ? "Joining…" : "Join" }}
            </button>
          </div>
        </div>

        <p v-if="hint" class="text-xs text-zinc-600">
          {{ hint }}
        </p>
      </div>
      </template>
    </CoopRoomHub>

    <BigPictureKeyboard
      v-if="mode === 'lan'"
      :visible="showKeyboard"
      :model-value="joinCode"
      placeholder="ABC-123"
      @update:model-value="joinCode = $event"
      @close="showKeyboard = false"
      @submit="onSubmitCode"
    />
  </div>
</template>

<script setup lang="ts">
import { useBpFocusableGroup } from "~/composables/bp-focusable";
import { useFocusNavigation } from "~/composables/focus-navigation";
import { useCoopRoom } from "~/composables/coop-room";
import {
  elevationHint,
  formatRoomCode,
  unavailableReason,
} from "~/composables/coop-room-logic";
import { useDisplayName } from "~/composables/use-display-name";
import BigPictureKeyboard from "~/components/bigpicture/BigPictureKeyboard.vue";
import BigPictureArchipelago from "~/components/bigpicture/BigPictureArchipelago.vue";

definePageMeta({ layout: "bigpicture" });

const {
  room,
  status,
  statusError,
  members,
  busy,
  error,
  isHost,
  sessionEnded,
  codeCopied,
  hostIp,
  hostIpCopied,
  roomGameName,
  pendingRoom,
  pendingError,
  displayCode,
  loadStatus,
  copyCode,
  copyHostIp,
  join,
  leave,
  checkMine,
  rejoinPending,
  leavePending,
  dismissSessionEnded,
} = useCoopRoom();

const devPreview = useSharedPlayPreview();
const mode = useCoopRoomMode();

const joinCode = ref("");
const confirmingLeave = ref(false);
const showKeyboard = ref(false);

const unavailable = computed(() => unavailableReason(status.value));
const hint = computed(() => elevationHint(status.value));

function onJoin() {
  join(joinCode.value);
}
function onSubmitCode() {
  showKeyboard.value = false;
  onJoin();
}
async function doLeave() {
  confirmingLeave.value = false;
  await leave();
}

const els: { code: HTMLElement | null } = { code: null };
async function onRejoin() {
  if (await rejoinPending()) await nextTick(() => focusNav.focusElement(els.code));
}

const focusNav = useFocusNavigation();
const registerAction = useBpFocusableGroup("content");

watch(mode, (view) => {
  showKeyboard.value = false;
  confirmingLeave.value = false;
  if (view === "lan") refreshLan();
});

function refreshLan() {
  void loadStatus();
  // Active room polling is owned by the app-wide co-op plugin.
  if (!room.value) {
    void checkMine();
  }
}

onMounted(() => {
  // Flip an old hostname label to the account name (or a custom one) so it's
  // correct in both co-op and Archipelago before anyone sees it.
  useDisplayName().ensure();
  if (mode.value === "lan") refreshLan();
  focusNav.autoFocusContent("content");
});
</script>
