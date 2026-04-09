<script lang="ts">
  import { onMount } from "svelte";
  import TabBar from "$lib/components/TabBar.svelte";
  import TerminalPane from "$lib/components/TerminalPane.svelte";
  import SettingsPanel from "$lib/components/SettingsPanel.svelte";
  import { tabStore } from "$lib/state/tabs.svelte";
  import { configStore } from "$lib/state/config.svelte";
  import { createSession } from "$lib/ipc";

  let showSettings = $state(false);

  onMount(async () => {
    await configStore.load();
    try {
      const sessionId = await createSession();
      tabStore.addTab(sessionId);
    } catch (err) {
      console.error("Failed to create initial session:", err);
    }
  });
</script>

<div class="app">
  <div class="top-bar">
    <TabBar />
    <button
      class="settings-btn"
      onclick={() => (showSettings = true)}
      aria-label="Open settings"
      title="Settings"
    >
      ⚙
    </button>
  </div>

  <div class="terminal-area">
    {#each tabStore.tabs as tab (tab.id)}
      <TerminalPane
        sessionId={tab.sessionId}
        active={tabStore.activeTabId === tab.id}
      />
    {/each}
  </div>

  <SettingsPanel show={showSettings} onclose={() => (showSettings = false)} />
</div>

<style>
  :global(*, *::before, *::after) {
    box-sizing: border-box;
  }

  :global(body) {
    margin: 0;
    padding: 0;
    background: #1a1a1a;
    color: #d4d4d4;
    font-family:
      -apple-system,
      BlinkMacSystemFont,
      "Segoe UI",
      sans-serif;
    overflow: hidden;
  }

  .app {
    display: flex;
    flex-direction: column;
    height: 100dvh;
    overflow: hidden;
  }

  .top-bar {
    display: flex;
    align-items: stretch;
    flex-shrink: 0;
    height: 36px;
  }

  .terminal-area {
    flex: 1;
    position: relative;
    overflow: hidden;
  }

  .settings-btn {
    padding: 0 14px;
    background: #252525;
    border: none;
    border-bottom: 1px solid #3a3a3a;
    border-left: 1px solid #3a3a3a;
    color: #666;
    cursor: pointer;
    font-size: 16px;
    flex-shrink: 0;
    transition: color 0.1s, background 0.1s;
  }

  .settings-btn:hover {
    color: #fff;
    background: #2e2e2e;
  }
</style>
