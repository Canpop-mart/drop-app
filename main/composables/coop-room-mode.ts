export const coopRoomModes = {
  host: {
    title: "Host a game",
    description: "Choose a game to see how friends can join you.",
  },
  lan: {
    title: "LAN Play",
    description: "Manage your room or join a friend with a LAN room code.",
  },
  archipelago: {
    title: "Archipelago",
    description: "Connect your games in a multiworld randomizer.",
  },
  shared: {
    title: "Shared Play",
    description: "Stream the host's game and join as a local player.",
  },
} as const;

export type CoopRoomView = "home" | keyof typeof coopRoomModes;

export function useCoopRoomMode() {
  const route = useRoute();
  const router = useRouter();
  return computed<CoopRoomView>({
    get() {
      const requested = route.query.mode ?? route.query.tab;
      if (requested === "coop") return "lan";
      if (
        requested === "host" ||
        requested === "lan" ||
        requested === "archipelago" ||
        requested === "shared"
      ) {
        return requested;
      }
      return "home";
    },
    set(view) {
      const mode = view === "home" ? undefined : view;
      if (mode === route.query.mode && !route.query.tab) return;
      void router.push({ query: { ...route.query, tab: undefined, mode } });
    },
  });
}
