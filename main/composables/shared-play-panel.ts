import { invoke } from "@tauri-apps/api/core";

export interface SharedPlayPanelState {
  available: boolean;
  canHost: boolean;
  canJoin: boolean;
  hostGame: { id: string | null; mName: string } | null;
  hosting: boolean;
  receiving: boolean;
  invitations: {
    id: string;
    sessionId: string;
    hostName: string;
    gameName: string;
    status: string;
  }[];
  guests: { id: string; name: string; status: string; seat: number | null }[];
  error: string | null;
}

export function fetchSharedPlayPanel() {
  return invoke<SharedPlayPanelState>("shared_play_panel");
}
