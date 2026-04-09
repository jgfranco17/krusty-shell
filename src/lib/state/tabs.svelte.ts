export interface Tab {
  id: string;
  sessionId: string;
  title: string;
}

class TabStore {
  tabs: Tab[] = $state([]);
  activeTabId: string | null = $state(null);
  private counter = 0;

  addTab(sessionId: string): string {
    this.counter++;
    const id = crypto.randomUUID();
    this.tabs.push({ id, sessionId, title: `Shell ${this.counter}` });
    this.activeTabId = id;
    return id;
  }

  closeTab(id: string): void {
    const idx = this.tabs.findIndex((t) => t.id === id);
    if (idx === -1) return;
    this.tabs.splice(idx, 1);
    if (this.activeTabId === id) {
      this.activeTabId = this.tabs[Math.max(0, idx - 1)]?.id ?? null;
    }
  }

  setActive(id: string): void {
    this.activeTabId = id;
  }
}

export const tabStore = new TabStore();
