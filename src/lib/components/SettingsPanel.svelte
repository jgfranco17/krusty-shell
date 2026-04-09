<script lang="ts">
  import { configStore } from "$lib/state/config.svelte";
  import type { AppConfig, EnvVar } from "$lib/ipc";

  let { show, onclose }: { show: boolean; onclose: () => void } = $props();

  // Local draft — initialized from global config when panel opens
  let draft: AppConfig = $state({ default_shell: null, env_vars: [] });

  $effect(() => {
    if (show) {
      // Deep clone so edits don't mutate global state until Save
      draft = JSON.parse(JSON.stringify(configStore.config));
    }
  });

  function addEnvVar() {
    draft.env_vars.push({ key: "", value: "", enabled: true });
  }

  function removeEnvVar(index: number) {
    draft.env_vars.splice(index, 1);
  }

  async function save() {
    try {
      await configStore.persist(draft);
      onclose();
    } catch (err) {
      console.error("Failed to save config:", err);
    }
  }

  function handleOverlayClick(e: MouseEvent) {
    if (e.target === e.currentTarget) onclose();
  }

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === "Escape") onclose();
  }
</script>

{#if show}
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <div
    class="overlay"
    role="dialog"
    tabindex="-1"
    aria-modal="true"
    aria-label="Settings"
    onclick={handleOverlayClick}
    onkeydown={handleKeydown}
  >
    <div class="panel">
      <div class="panel-header">
        <h2>Settings</h2>
        <button class="close-btn" onclick={onclose} aria-label="Close settings"
          >×</button
        >
      </div>

      <div class="panel-body">
        <section>
          <h3>Default Shell</h3>
          <input
            type="text"
            class="text-input"
            placeholder="Auto-detect from $SHELL"
            value={draft.default_shell ?? ""}
            oninput={(e) => {
              const v = (e.currentTarget as HTMLInputElement).value.trim();
              draft.default_shell = v || null;
            }}
          />
          <p class="hint">
            Leave blank to use the value of <code>$SHELL</code>. Takes effect
            on new tabs only.
          </p>
        </section>

        <section>
          <h3>Environment Variables</h3>
          <div class="env-table">
            {#each draft.env_vars as envVar, i (i)}
              <div class="env-row">
                <input
                  type="checkbox"
                  bind:checked={envVar.enabled}
                  title="Enable this variable"
                  aria-label="Enable {envVar.key}"
                />
                <input
                  type="text"
                  class="env-input key"
                  placeholder="KEY"
                  bind:value={envVar.key}
                />
                <span class="equals">=</span>
                <input
                  type="text"
                  class="env-input val"
                  placeholder="value"
                  bind:value={envVar.value}
                />
                <button
                  class="delete-btn"
                  onclick={() => removeEnvVar(i)}
                  aria-label="Delete variable"
                  title="Delete">×</button
                >
              </div>
            {/each}
          </div>
          <button class="add-btn" onclick={addEnvVar}>+ Add Variable</button>
        </section>
      </div>

      <div class="panel-footer">
        <button class="btn-secondary" onclick={onclose}>Cancel</button>
        <button class="btn-primary" onclick={save}>Save</button>
      </div>
    </div>
  </div>
{/if}

<style>
  .overlay {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.6);
    display: flex;
    align-items: center;
    justify-content: center;
    z-index: 100;
    backdrop-filter: blur(2px);
  }

  .panel {
    background: #242424;
    border: 1px solid #3a3a3a;
    border-radius: 8px;
    width: 560px;
    max-width: 90vw;
    max-height: 80vh;
    display: flex;
    flex-direction: column;
    box-shadow: 0 20px 60px rgba(0, 0, 0, 0.5);
  }

  .panel-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 16px 20px;
    border-bottom: 1px solid #3a3a3a;
    flex-shrink: 0;
  }

  .panel-header h2 {
    margin: 0;
    font-size: 16px;
    font-weight: 600;
    color: #e0e0e0;
  }

  .close-btn {
    background: transparent;
    border: none;
    color: #777;
    font-size: 20px;
    cursor: pointer;
    padding: 2px 6px;
    border-radius: 4px;
    line-height: 1;
  }

  .close-btn:hover {
    color: #fff;
    background: #3a3a3a;
  }

  .panel-body {
    flex: 1;
    overflow-y: auto;
    padding: 20px;
    display: flex;
    flex-direction: column;
    gap: 24px;
  }

  section h3 {
    margin: 0 0 10px;
    font-size: 13px;
    font-weight: 600;
    color: #a0a0a0;
    text-transform: uppercase;
    letter-spacing: 0.06em;
  }

  .text-input {
    width: 100%;
    box-sizing: border-box;
    background: #1a1a1a;
    border: 1px solid #3a3a3a;
    border-radius: 5px;
    color: #d4d4d4;
    font-size: 13px;
    padding: 8px 10px;
    outline: none;
    font-family: "Cascadia Code", "Fira Code", monospace;
  }

  .text-input:focus {
    border-color: #4d9cf8;
  }

  .hint {
    margin: 6px 0 0;
    font-size: 12px;
    color: #666;
  }

  .hint code {
    color: #999;
    background: #1a1a1a;
    padding: 1px 4px;
    border-radius: 3px;
  }

  .env-table {
    display: flex;
    flex-direction: column;
    gap: 6px;
    margin-bottom: 10px;
  }

  .env-row {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .env-row input[type="checkbox"] {
    flex-shrink: 0;
    accent-color: #4d9cf8;
    width: 15px;
    height: 15px;
    cursor: pointer;
  }

  .env-input {
    background: #1a1a1a;
    border: 1px solid #3a3a3a;
    border-radius: 4px;
    color: #d4d4d4;
    font-size: 12px;
    padding: 6px 8px;
    outline: none;
    font-family: "Cascadia Code", "Fira Code", monospace;
  }

  .env-input:focus {
    border-color: #4d9cf8;
  }

  .env-input.key {
    width: 140px;
    flex-shrink: 0;
  }

  .env-input.val {
    flex: 1;
    min-width: 0;
  }

  .equals {
    color: #555;
    font-size: 13px;
    flex-shrink: 0;
  }

  .delete-btn {
    background: transparent;
    border: none;
    color: #555;
    font-size: 16px;
    cursor: pointer;
    padding: 2px 6px;
    border-radius: 3px;
    flex-shrink: 0;
    line-height: 1;
  }

  .delete-btn:hover {
    background: #3d2020;
    color: #f14c4c;
  }

  .add-btn {
    background: transparent;
    border: 1px dashed #3a3a3a;
    border-radius: 5px;
    color: #777;
    font-size: 12px;
    padding: 7px 12px;
    cursor: pointer;
    width: 100%;
    text-align: left;
    transition: border-color 0.1s, color 0.1s;
  }

  .add-btn:hover {
    border-color: #4d9cf8;
    color: #4d9cf8;
  }

  .panel-footer {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    padding: 14px 20px;
    border-top: 1px solid #3a3a3a;
    flex-shrink: 0;
  }

  .btn-secondary {
    background: transparent;
    border: 1px solid #3a3a3a;
    border-radius: 5px;
    color: #aaa;
    font-size: 13px;
    padding: 7px 16px;
    cursor: pointer;
    transition: border-color 0.1s, color 0.1s;
  }

  .btn-secondary:hover {
    border-color: #666;
    color: #fff;
  }

  .btn-primary {
    background: #4d9cf8;
    border: 1px solid #4d9cf8;
    border-radius: 5px;
    color: #fff;
    font-size: 13px;
    font-weight: 600;
    padding: 7px 16px;
    cursor: pointer;
    transition: background 0.1s;
  }

  .btn-primary:hover {
    background: #3a8de8;
    border-color: #3a8de8;
  }
</style>
