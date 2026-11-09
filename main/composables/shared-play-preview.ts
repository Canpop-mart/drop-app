import { invoke } from "@tauri-apps/api/core";

export function useSharedPlayPreview() {
  const available = useState<boolean | null>("shared-play-preview", () => null);
  onMounted(async () => {
    if (available.value !== null) return;
    try {
      available.value = await invoke<boolean>("shared_play_preview_available");
    } catch {
      // Older clients do not expose the preview command.
      available.value = false;
    }
  });
  return available;
}
