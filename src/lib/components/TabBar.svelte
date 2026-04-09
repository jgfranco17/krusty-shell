<script lang="ts">
  import { tabStore } from "$lib/state/tabs.svelte";
  import { createSession, closeSession } from "$lib/ipc";

  async function newTab() {
    try {
      const sessionId = await createSession();
      tabStore.addTab(sessionId);
    } catch (err) {
      console.error("Failed to create session:", err);
    }
  }

  async function removeTab(
    tabId: string,
    sessionId: string,
    event: MouseEvent | KeyboardEvent
  ) {
    event.stopPropagation();
    try {
      await closeSession(sessionId);
    } catch (err) {
      console.error("Failed to close session:", err);
    }
    tabStore.closeTab(tabId);
  }
</script>

<div class="tabbar" role="tablist">
  {#each tabStore.tabs as tab (tab.id)}
    <button
      class="tab"
      class:active={tabStore.activeTabId === tab.id}
      role="tab"
      aria-selected={tabStore.activeTabId === tab.id}
      onclick={() => tabStore.setActive(tab.id)}
    >
      <span class="tab-title">{tab.title}</span>
      <span
        class="tab-close"
        role="button"
        tabindex="0"
        aria-label="Close {tab.title}"
        onclick={(e) => removeTab(tab.id, tab.sessionId, e)}
        onkeydown={(e) =>
          e.key === "Enter" && removeTab(tab.id, tab.sessionId, e)}
      >×</span>
    </button>
  {/each}

  <button class="new-tab" onclick={newTab} aria-label="New tab" title="New tab"
    >+</button
  >
</div>

<style>
  .tabbar {
    display: flex;
    align-items: stretch;
    background: #252525;
    border-bottom: 1px solid #3a3a3a;
    overflow-x: auto;
    flex: 1;
    min-width: 0;
    scrollbar-width: none;
  }

  .tabbar::-webkit-scrollbar {
    display: none;
  }

  .tab {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 0 14px;
    background: transparent;
    border: none;
    border-right: 1px solid #3a3a3a;
    color: #777;
    cursor: pointer;
    white-space: nowrap;
    font-size: 13px;
    min-width: 100px;
    transition: background 0.1s, color 0.1s;
    position: relative;
  }

  .tab:hover {
    background: #2e2e2e;
    color: #bbb;
  }

  .tab.active {
    background: #1a1a1a;
    color: #ebebeb;
    border-bottom: 2px solid #4d9cf8;
  }

  .tab-title {
    flex: 1;
    text-align: left;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .tab-close {
    opacity: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    width: 18px;
    height: 18px;
    border-radius: 3px;
    font-size: 14px;
    line-height: 1;
    color: #777;
    flex-shrink: 0;
    transition: opacity 0.1s, background 0.1s;
  }

  .tab:hover .tab-close,
  .tab.active .tab-close {
    opacity: 1;
  }

  .tab-close:hover {
    background: #555;
    color: #fff;
  }

  .new-tab {
    padding: 0 16px;
    background: transparent;
    border: none;
    border-right: 1px solid #3a3a3a;
    color: #666;
    cursor: pointer;
    font-size: 20px;
    line-height: 1;
    flex-shrink: 0;
    transition: color 0.1s, background 0.1s;
  }

  .new-tab:hover {
    color: #fff;
    background: #2e2e2e;
  }
</style>
