// Takes the fork's screenshots in docs/screenshots/fork/ from the real page,
// run in a browser with the backend answered by mocks.js. See README.md.
//
//   node tools/screenshots/take.mjs [name ...]
import { createRequire } from "node:module";
import { fileURLToPath } from "node:url";
import path from "node:path";
import { createServer } from "vite";

const require = createRequire(import.meta.url);
const { chromium } = require("playwright");

const here = path.dirname(fileURLToPath(import.meta.url));
const repo = path.resolve(here, "../..");
const out = path.join(repo, "docs/screenshots/fork");
process.chdir(repo);

const server = await createServer({ configFile: path.join(here, "vite.config.mjs"), root: repo, logLevel: "warn" });
await server.listen();
const url = server.resolvedUrls.local[0];
const browser = await chromium.launch();

// A fresh window, unlocked, with its server tabs connected. `store`: what
// this device has kept (localStorage) before the app starts.
const defaults = {
  "submarine-session-tree-open": "0",
  "submarine-session-tree-expanded-demo": "[1,2]",
  "submarine-ai-pane-folded": "1",
};
async function open(store = {}, size = { width: 1400, height: 900 }) {
  store = { ...defaults, ...store };
  const context = await browser.newContext({ viewport: size, deviceScaleFactor: 2, locale: "en-GB", timezoneId: "UTC" });
  await context.addInitScript((s) => { for (const [k, v] of Object.entries(s)) localStorage.setItem(k, v); }, store);
  const page = await context.newPage();
  page.on("pageerror", (e) => console.warn(`  page error: ${e.message}`));
  await page.goto(url);
  await page.getByRole("button", { name: "web1" }).first().waitFor();
  await page.waitForTimeout(1500);
  return page;
}

const save = async (page, name, clip) => {
  const file = path.join(out, `${name}.png`);
  await page.waitForTimeout(400);
  await page.screenshot({ path: file, clip, animations: "disabled" });
  const missing = await page.evaluate(() => [...window.__unhandled].sort());
  console.log(`${name}.png${missing.length ? `  (unanswered: ${missing.join(", ")})` : ""}`);
  await page.context().close();
};

// The box around an element, with some room.
const around = async (locator, pad = 16) => {
  const b = await locator.boundingBox();
  return { x: Math.max(0, b.x - pad), y: Math.max(0, b.y - pad), width: b.width + 2 * pad, height: b.height + 2 * pad };
};

const treeServer = (page, name) => page.locator("aside, nav, div").getByText(name, { exact: true }).last();

const shots = {
  // Settings › AI tools, with the tab row.
  async "settings-tabs"() {
    const page = await open({}, { width: 1400, height: 1000 });
    await page.getByTitle("Settings").first().click();
    await page.getByRole("tab", { name: "AI tools" }).click();
    await page.getByText("Folders the AI may copy into").waitFor();
    await save(page, "settings-tabs", { x: 0, y: 0, width: 1400, height: 1000 });
  },

  // Import servers › From Termius: its hosts, with their folders, keys,
  // forwards and proxy, and the line for its snippets (#351).
  async "import-termius"() {
    const page = await open({}, { width: 1400, height: 1000 });
    await page.getByTitle("Servers", { exact: true }).first().click();
    await page.getByRole("button", { name: "Add server" }).first().click();
    await page.getByRole("button", { name: "Import servers" }).click();
    await page.getByRole("button", { name: "From Termius" }).click();
    await page.getByText("switch-1").waitFor();
    await page.getByText("Select all (4)").click();
    await page.evaluate(() => document.activeElement?.blur());
    const dialog = page.getByText("From Termius").locator("xpath=ancestor::div[contains(@class,'rounded')][last()]");
    await save(page, "import-termius", await around(dialog, 8));
  },

  // The AI panel: one command on three servers, a copy, a follow running.
  async "ai-card-group"() {
    const page = await open();
    await page.getByRole("button", { name: "AI panel" }).click();
    await save(page, "ai-card-group");
  },

  // A server tab's menu, with Open in new window (#344).
  async "tab-window"() {
    const page = await open();
    const web1 = page.getByRole("button", { name: "web1" }).first();
    const at = await web1.boundingBox();
    await web1.click({ button: "right", position: { x: 12, y: at.height - 2 } }); // below its name
    const item = page.getByRole("button", { name: "Open in new window" });
    await item.hover();
    const menu = item.locator("xpath=..");
    const tab = at;
    const box = await menu.boundingBox();
    // The menu's box is wider than its words; the picture stops after them.
    const x = Math.max(0, Math.min(tab.x, box.x) - 16);
    const y = Math.max(0, tab.y - 40);
    await save(page, "tab-window", { x, y, width: box.x + 300 - x, height: box.y + box.height + 16 - y });
  },

  // Push files to servers, at its summary.
  async "bulk-push"() {
    const page = await open();
    await page.getByRole("button", { name: "web1" }).first().click({ button: "right" });
    await page.getByText("Push files to servers…").click();
    const dialog = page.getByRole("dialog", { name: "Push files to servers" });
    await dialog.getByRole("button", { name: "All" }).click();
    await dialog.getByRole("button", { name: /Choose files/ }).click();
    await dialog.locator("input.font-mono").fill("~/releases");
    await dialog.getByRole("button", { name: "Next" }).click();
    await dialog.getByRole("button", { name: "Start" }).waitFor();
    await save(page, "bulk-push", await around(dialog));
  },

  // A server's kept sessions (the session tree's Sessions…).
  async "kept-sessions"() {
    const page = await open({ "submarine-session-tree-open": "1" });
    await treeServer(page, "web1").click({ button: "right" });
    await page.getByRole("button", { name: "Sessions…" }).click();
    const dialog = page.getByRole("dialog");
    await dialog.getByText("Session 1").waitFor();
    await save(page, "kept-sessions", await around(dialog, 24));
  },

  // Settings › Servers & sessions: Keep sessions between connections.
  async "keep-sessions-setting"() {
    const page = await open({}, { width: 1400, height: 1400 });
    await page.getByTitle("Settings").first().click();
    await page.getByRole("tab", { name: "Servers & sessions" }).click();
    // Down to the setting itself, wherever the tab's other cards put it.
    const keep = await page.getByRole("switch", { name: "Keep sessions between connections" }).boundingBox();
    await save(page, "keep-sessions-setting", { x: 0, y: 0, width: 1400, height: Math.min(1400, Math.ceil(keep.y + keep.height + 100)) });
  },

  // A server's AI approval: the three levels.
  async "ai-levels"() {
    const page = await open({ "submarine-session-tree-open": "1" }, { width: 1400, height: 1200 });
    await treeServer(page, "web1").click({ button: "right" });
    await page.getByRole("button", { name: "Claude Code & Codex approval…" }).click();
    const dialog = page.getByRole("dialog", { name: "Claude Code & Codex approval: web1" });
    await save(page, "ai-levels", await around(dialog, 24));
  },

  // Broadcast on one screen (#218): ticking servers puts their terminals on
  // the Wall, and typing in any of them goes to all of them.
  async broadcast() {
    const page = await open();
    await page.getByRole("button", { name: "Broadcast input" }).click();
    await page.getByRole("button", { name: "All", exact: true }).click();
    // The menu closes with a click outside it.
    await page.mouse.click(700, 600);
    const tiles = page.locator(".xterm-screen:visible");
    await tiles.nth(2).waitFor();
    // The third one paused: it's left out, and says so.
    await page.getByRole("button", { name: "Pause", exact: true }).nth(2).click();
    // Typed in one tile, it goes to the other one that isn't paused.
    await tiles.first().click();
    await page.keyboard.type("uptime\r", { delay: 20 });
    await page.waitForTimeout(1500);
    await save(page, "broadcast");
  },

  // A folder in the session tree is a group to Broadcast to.
  async "broadcast-folder"() {
    const page = await open({ "submarine-session-tree-open": "1", "submarine-session-tree-expanded-demo": "[1,2]" });
    await page.getByText("Production", { exact: true }).first().click({ button: "right" });
    await page.getByRole("button", { name: /Broadcast to all in this folder/ }).waitFor();
    await page.getByRole("button", { name: /Broadcast to all in this folder/ }).hover();
    await save(page, "broadcast-folder");
  },

  // A folder shared with an AI tab in one step (#356).
  async "ai-share-folder"() {
    const page = await open({ "submarine-session-tree-open": "1", "submarine-session-tree-expanded-demo": "[1,2]" });
    await page.getByText("Production", { exact: true }).first().click({ button: "right" });
    const item = page.getByRole("button", { name: /^Share with .* \(3\)$/ }).first();
    await item.waitFor();
    await item.hover();
    const menu = item.locator("xpath=ancestor::div[contains(@class, 'z-[9999]')][1]");
    await save(page, "ai-share-folder", await around(menu, 24));
  },

  // The AI pane's ticks: which open servers the AI tab may ask about (#356).
  async "ai-share-picks"() {
    const page = await open({ "submarine-ai-pane-folded": "0" });
    const toggle = page.getByRole("button", { name: /^Servers \d+\/\d+$/ });
    await toggle.waitFor();
    await toggle.click();
    const picks = page.getByRole("group", { name: /^Servers shared with / });
    await picks.waitFor();
    await save(page, "ai-share-picks", await around(picks, 60));
  },

  // A server tab's Share with AI ▾ (#383): share it, or tick many open
  // servers at once, and share the tabs opened from now on.
  async "ai-share-menu"() {
    const page = await open();
    const more = page.getByRole("button", { name: "Share many tabs with AI" }).first();
    await more.waitFor();
    await more.click();
    const menu = page.getByRole("menu").filter({ hasText: /^Share .* with/ }).first();
    await menu.waitFor();
    const toggle = menu.getByRole("button", { name: /^Servers \d+\/\d+$/ }).first();
    if (await toggle.count()) await toggle.click();
    await menu.getByRole("group", { name: /^Servers shared with / }).waitFor();
    await save(page, "ai-share-menu", await around(menu, 24));
  },

  // The title bar's AI panel: which open servers each AI tab may ask about,
  // ticked from a list as Broadcast's menu does (#363).
  async "ai-share-panel"() {
    const page = await open();
    await page.getByRole("button", { name: "AI panel" }).click();
    const panel = page.getByRole("complementary", { name: "AI panel" });
    const toggle = panel.getByRole("button", { name: /^Servers \d+\/\d+$/ }).first();
    await toggle.waitFor();
    await toggle.click();
    await panel.getByRole("group", { name: /^Servers shared with / }).waitFor();
    const box = await panel.boundingBox();
    await save(page, "ai-share-panel", { x: box.x, y: box.y, width: box.width, height: Math.min(box.height, 420) });
  },

  // Send to all: a set of commands for every Broadcast server, and who's left out.
  async "broadcast-send"() {
    const page = await open();
    await page.getByRole("button", { name: "Broadcast input" }).click();
    await page.getByRole("button", { name: "All", exact: true }).click();
    await page.mouse.click(700, 600);
    await page.locator(".xterm-screen:visible").nth(2).waitFor();
    await page.getByRole("button", { name: "Pause", exact: true }).nth(2).click();
    await page.getByRole("button", { name: "Send…" }).click();
    await page.getByRole("dialog", { name: "Send to all" }).locator("textarea").fill(
      "mkdir -p ~/.ssh && chmod 700 ~/.ssh\necho 'ssh-ed25519 AAAAC3Nza… ops@laptop' >> ~/.ssh/authorized_keys\nchmod 600 ~/.ssh/authorized_keys",
    );
    await save(page, "broadcast-send");
  },
};

// The box around two elements and what's between them, with some room.
const spanning = async (from, to, pad = 16) => {
  const a = await from.boundingBox();
  const b = await to.boundingBox();
  const x = Math.min(a.x, b.x) - pad, y = Math.min(a.y, b.y) - pad;
  return { x: Math.max(0, x), y: Math.max(0, y), width: Math.max(a.x + a.width, b.x + b.width) - x + pad, height: Math.max(a.y + a.height, b.y + b.height) - y + pad };
};

// The settings card a heading or text is in.
const cardOf = (locator) => locator.locator("xpath=ancestor::div[contains(@class, 'rounded-2xl')][1]");

Object.assign(shots, {
  // The session tree beside a terminal whose output is highlighted.
  async "highlighting-and-tree"() {
    const page = await open({ "submarine-session-tree-open": "1", "submarine-session-tree-expanded-demo": "[1,2]" });
    await page.getByRole("button", { name: "web2" }).first().click();
    await page.getByText("CRITICAL").first().waitFor();
    await save(page, "highlighting-and-tree");
  },

  // Home's shell menu: the login shell as the default, and the others.
  async "home-shells"() {
    const page = await open();
    await page.getByRole("button", { name: "Home" }).first().click();
    await page.getByTitle("Choose a shell").first().click();
    await page.getByText("your login shell").waitFor();
    await save(page, "home-shells", { x: 0, y: 0, width: 800, height: 420 });
  },

  // Settings › Terminal: the color schemes and their preview.
  async "color-schemes"() {
    const page = await open({}, { width: 1400, height: 1700 });
    await page.getByTitle("Settings").first().click();
    await page.getByRole("tab", { name: "Terminal" }).click();
    await save(page, "color-schemes", await spanning(page.getByText("Colors", { exact: true }), page.getByRole("button", { name: "Use my own scheme…" })));
  },

  // Settings › Terminal: syntax highlighting.
  async "highlight-settings"() {
    const page = await open({}, { width: 1400, height: 2600 });
    await page.getByTitle("Settings").first().click();
    await page.getByRole("tab", { name: "Terminal" }).click();
    const card = cardOf(page.getByText("Highlighting", { exact: true }).first());
    await save(page, "highlight-settings", await around(card, 8));
  },

  // Settings › Help: Troubleshooting.
  async troubleshooting() {
    const page = await open();
    await page.getByTitle("Settings").first().click();
    await page.getByRole("tab", { name: "Help" }).click();
    const heading = page.getByText("Troubleshooting", { exact: true });
    await save(page, "troubleshooting", await spanning(heading, cardOf(page.getByRole("button", { name: /Copy diagnostics/i })), 12));
  },

  // Right-click on a file name in a terminal: Paste, Copy path, Edit locally.
  async "terminal-file-menu"() {
    const page = await open();
    await page.getByRole("button", { name: "web2" }).first().click();
    const word = page.locator(".xterm-rows").getByText("/var/log/app.log").first();
    await word.waitFor();
    const b = await word.boundingBox();
    // The middle of the path, not the middle of the line it's in.
    const line = await word.textContent();
    const at = line.indexOf("/var/log/app.log") + 8;
    await page.mouse.click(b.x + (b.width * at) / line.length, b.y + b.height / 2, { button: "right" });
    const menu = page.locator("[data-file-menu]");
    await menu.waitFor();
    const rows = await word.locator("xpath=ancestor::div[contains(@class, 'xterm-rows')][1]").boundingBox();
    await save(page, "terminal-file-menu", { x: Math.max(0, rows.x - 12), y: Math.max(0, b.y - 16), width: 760, height: 260 });
  },

  // An AI app you started yourself (#387), waiting for your OK in the AI panel.
  async "ai-connect-ask"() {
    const page = await open({ "mock-connect-ask": "1" });
    await page.getByRole("button", { name: "AI panel" }).click();
    const card = page.getByRole("group", { name: "T3 Code wants to connect" });
    await card.waitFor();
    await save(page, "ai-connect-ask", await around(card, 12));
  },

  // Settings › AI tools: the line each AI app you start yourself is given (#387).
  async "ai-outside-apps"() {
    const page = await open({}, { width: 1400, height: 1000 });
    await page.getByTitle("Settings").first().click();
    await page.getByRole("tab", { name: "AI tools" }).click();
    const card = page.getByRole("group", { name: "AI apps you start yourself" });
    await card.waitFor();
    await card.scrollIntoViewIfNeeded();
    await save(page, "ai-outside-apps", await around(card, 16));
  },

  // The AI asking for a server by name, on its card in the AI panel.
  async "ai-server-ask"() {
    const page = await open({ "mock-server-ask": "1" });
    await page.getByRole("button", { name: "AI panel" }).click();
    const card = page.getByText("asks to use").locator("xpath=ancestor::div[contains(@class, 'rounded-xl')][1]");
    await card.waitFor();
    await save(page, "ai-server-ask", await around(card, 12));
  },

  // A name several saved servers have (#230): pick the one to share.
  async "ai-server-ask-many"() {
    const page = await open({ "mock-server-ask": "many" });
    await page.getByRole("button", { name: "AI panel" }).click();
    const card = page.getByText("Share the one you mean").locator("xpath=ancestor::div[contains(@class, 'rounded-xl')][1]");
    await card.waitFor();
    await save(page, "ai-server-ask-many", await around(card, 12));
  },

  // The Profile panel, syncing through a git repository of your own.
  async "own-storage-sync"() {
    const page = await open({}, { width: 1000, height: 1200 });
    await page.getByTitle(/^Profile/).first().click();
    const sync = page.getByRole("button", { name: /Sync now/ });
    await sync.click();
    await page.getByText(/Last synced/).waitFor();
    await save(page, "own-storage-sync", await spanning(page.getByText("git@git.example.com:team/submarine-profiles.git").first(), page.getByText("Computers syncing this profile").locator("xpath=..")));
  },
});

const wanted = process.argv.slice(2);
try {
  for (const [name, take] of Object.entries(shots)) {
    if (wanted.length && !wanted.includes(name)) continue;
    try { await take(); } catch (e) { console.error(`${name}: ${e.message.split("\n")[0]}`); }
  }
} finally {
  await browser.close();
  await server.close();
}
