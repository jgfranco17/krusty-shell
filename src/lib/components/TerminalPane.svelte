<script lang="ts">
  import { onMount, onDestroy } from "svelte";
  import { listen } from "@tauri-apps/api/event";
  import { writeToSession, resizeSession } from "$lib/ipc";

  let { sessionId, active }: { sessionId: string; active: boolean } = $props();

  let container: HTMLDivElement;
  let cleanup: (() => void) | undefined;

  onMount(async () => {
    const { Terminal } = await import("@xterm/xterm");
    const { FitAddon } = await import("@xterm/addon-fit");
    const { WebLinksAddon } = await import("@xterm/addon-web-links");

    const term = new Terminal({
      cursorBlink: true,
      fontFamily: '"Cascadia Code", "Fira Code", "JetBrains Mono", monospace',
      fontSize: 14,
      theme: {
        background: "#1a1a1a",
        foreground: "#d4d4d4",
        cursor: "#d4d4d4",
        selectionBackground: "#264f78",
        black: "#1a1a1a",
        brightBlack: "#555",
        red: "#f14c4c",
        brightRed: "#f14c4c",
        green: "#23d18b",
        brightGreen: "#23d18b",
        yellow: "#f5f543",
        brightYellow: "#f5f543",
        blue: "#3b8eea",
        brightBlue: "#3b8eea",
        magenta: "#bc3fbc",
        brightMagenta: "#d670d6",
        cyan: "#29b8db",
        brightCyan: "#29b8db",
        white: "#d4d4d4",
        brightWhite: "#e5e5e5",
      },
    });

    const fitAddon = new FitAddon();
    term.loadAddon(fitAddon);
    term.loadAddon(new WebLinksAddon());
    term.open(container);

    // Initial fit
    try {
      fitAddon.fit();
      resizeSession(sessionId, term.rows, term.cols);
    } catch (_) {}

    // Stream PTY output to terminal
    const unlisten = await listen<{ id: string; data: string }>(
      "pty-output",
      (event) => {
        if (event.payload.id === sessionId) {
          term.write(event.payload.data);
        }
      }
    );

    // Forward keystrokes to PTY
    term.onData((data: string) => writeToSession(sessionId, data));

    // Resize terminal when container changes size
    const ro = new ResizeObserver(() => {
      try {
        fitAddon.fit();
        resizeSession(sessionId, term.rows, term.cols);
      } catch (_) {}
    });
    ro.observe(container);

    cleanup = () => {
      unlisten();
      ro.disconnect();
      term.dispose();
    };
  });

  onDestroy(() => {
    cleanup?.();
  });
</script>

<div class="terminal-wrapper" class:active bind:this={container}></div>

<style>
  .terminal-wrapper {
    position: absolute;
    inset: 0;
    visibility: hidden;
    overflow: hidden;
  }

  .terminal-wrapper.active {
    visibility: visible;
  }

  /* Let xterm fill the container */
  :global(.terminal-wrapper .xterm) {
    height: 100%;
    padding: 4px 8px;
    box-sizing: border-box;
  }

  :global(.terminal-wrapper .xterm-viewport) {
    overflow-y: auto !important;
  }

  :global(.terminal-wrapper .xterm-screen) {
    height: 100% !important;
  }
</style>
