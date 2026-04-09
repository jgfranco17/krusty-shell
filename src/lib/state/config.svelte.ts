import type { AppConfig } from "$lib/ipc";
import { getConfig, saveConfig } from "$lib/ipc";

class ConfigStore {
  config: AppConfig = $state({ default_shell: null, env_vars: [] });

  async load(): Promise<void> {
    this.config = await getConfig();
  }

  async persist(config: AppConfig): Promise<void> {
    await saveConfig(config);
    this.config = config;
  }
}

export const configStore = new ConfigStore();
