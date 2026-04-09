import { invoke } from "@tauri-apps/api/core";

export interface EnvVar {
  key: string;
  value: string;
  enabled: boolean;
}

export interface AppConfig {
  default_shell: string | null;
  env_vars: EnvVar[];
}

export function createSession(shell?: string): Promise<string> {
  return invoke<string>("create_session", { shell: shell ?? null });
}

export function closeSession(id: string): Promise<void> {
  return invoke<void>("close_session", { id });
}

export function writeToSession(id: string, data: string): Promise<void> {
  return invoke<void>("write_to_session", { id, data });
}

export function resizeSession(
  id: string,
  rows: number,
  cols: number
): Promise<void> {
  return invoke<void>("resize_session", { id, rows, cols });
}

export function getConfig(): Promise<AppConfig> {
  return invoke<AppConfig>("get_config");
}

export function saveConfig(config: AppConfig): Promise<void> {
  return invoke<void>("save_config", { config });
}
