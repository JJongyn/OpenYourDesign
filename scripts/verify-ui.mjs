import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { chromium } from "playwright";

const address = "http://127.0.0.1:1421";
const vite = spawn(
  process.execPath,
  [
    "node_modules/vite/bin/vite.js",
    "--host",
    "127.0.0.1",
    "--port",
    "1421",
    "--strictPort",
  ],
  { stdio: "ignore" },
);
let browser;
try {
  for (let attempt = 0; ; attempt++) {
    try {
      if ((await fetch(address)).ok) break;
    } catch {}
    if (attempt >= 30) throw new Error("Vite did not start");
    await new Promise((resolve) => setTimeout(resolve, 200));
  }
  browser = await chromium.launch({ chromiumSandbox: true });
  const page = await browser.newPage({ viewport: { width: 900, height: 620 } });
  await page.addInitScript(() => {
    let rows = [];
    window.__TAURI_INTERNALS__ = {
      transformCallback: () => 1,
      invoke: async (name, args = {}) => {
        switch (name) {
          case "list":
            return rows.filter(
              (row) => !args.query || row.title.includes(args.query),
            );
          case "collections":
            return [];
          case "library_path":
            return "/testing/library";
          case "analysis_tasks":
            return [];
          case "thumb":
            return "data:image/gif;base64,R0lGODlhAQABAAD/ACwAAAAAAQABAAACADs=";
          case "providers":
            return [
              { id: "manual", live: "available", label: "Available offline", image_input: "local", structured_output: "local", isolation: "No external process and no network request." },
              { id: "codex", auth: "authenticated", live: "available", label: "Connected", version: "codex-cli 0.175.0", image_input: "yes", structured_output: "yes", isolation: "Ephemeral thread with no tools." },
              { id: "claude", auth: "authenticated", live: "blocked", label: "Limited capability", version: "Claude Code", image_input: "undocumented", structured_output: "yes", isolation: "Local boundary is not verified." },
              { id: "copilot", live: "blocked", label: "Unavailable", image_input: "unknown", structured_output: "unknown", isolation: "No executable was found." },
              { id: "openai", live: "blocked", label: "Authentication required", image_input: "yes", structured_output: "json", isolation: "HTTPS request after explicit approval." },
              { id: "anthropic", live: "blocked", label: "Authentication required", image_input: "yes", structured_output: "json", isolation: "HTTPS request after explicit approval." },
              { id: "fixture", live: "available", label: "Available offline", image_input: "local", structured_output: "local", isolation: "Fixed local test data." },
            ];
          case "provider_models":
            return [
              { provider: "codex", providerName: "ChatGPT", id: "gpt-6-luna", name: "GPT-6-Luna", description: "Fast and affordable model for easier tasks.", isDefault: true },
            ];
          case "provider_login":
            return true;
          case "shares":
            return [];
          case "agent_preview":
            return {
              status: "Not configured",
              detail: "The Codex server is available for local registration.",
              path: "/testing/config.toml",
              collision: false,
              other_servers: [],
              block: "[mcp_servers.openyourdesign]",
              installed: true,
              server_ready: true,
              server_path: "/testing/oyd-mcp",
              repair: "",
              host_status: "Not configured",
              host_detail: "The browser host is not installed.",
              claude: "Not configured",
              copilot: "Not configured",
              app_library: "/testing/library",
              codex_library: "Not set",
              host_library: "Not set",
              library_kind: "Local library",
              mismatch: false,
              activity: "",
              analysis_enabled: false,
              style_enabled: false,
            };
          case "plugin:event|listen":
            return 1;
          case "capture_page": {
            const a = {
              id: "test-link",
              title: new URL(args.url).hostname,
              kind: "web",
              created: "2026-12-14",
              source: args.url,
              palette: [],
              width: 1440,
              height: 900,
              tags: "",
              note: "",
              favorite: false,
              deleted: false,
              evidence: { capture: "playwright" },
            };
            rows = [a];
            return a;
          }
          case "provider_plan":
            return { blocked: false, reason: "", transmits: ["a preview"] };
          case "analyze_live":
            await new Promise((resolve) => setTimeout(resolve, 250));
            rows[0].summary = "Mock analysis";
            return rows[0];
          case "import_encoded": {
            const a = {
              id: "test-link",
              title: args.title,
              kind: "web",
              created: "2026-12-14",
              source: args.sourceUrl,
              palette: [],
              width: null,
              tags: "",
              note: "",
              favorite: false,
              deleted: false,
              evidence: {},
            };
            rows = [a];
            return a;
          }
          case "update":
            Object.assign(rows[0], args.changes);
            return rows[0];
          case "export":
            return true;
          case "render_text":
            return "# Mock reference\n\nUse this reference as the visual direction for a new design.\n\n## Color\n\nThe colors measured from the pixels are #111111.\n\n## Reference\n\n- Revision origin: No analysis";
          default:
            throw new Error(`Unexpected mock IPC: ${name}`);
        }
      },
    };
    window.__TAURI_EVENT_PLUGIN_INTERNALS__ = { unregisterListener: () => {} };
  });
  await page.goto(address);
  await page
    .getByRole("heading", { name: "Start your design library" })
    .waitFor();
  const emptyFooter = await page.locator("footer").boundingBox();
  assert(emptyFooter && emptyFooter.y + emptyFooter.height >= 600);
  assert.equal(await page.locator(".top-brand").evaluate((element) => getComputedStyle(element).paddingLeft), "36px");
  await page.keyboard.press("Control+n");
  await page.getByRole("dialog").waitFor();
  await page.getByLabel("Website URL").fill("http://example.com");
  await page.getByRole("button", { name: "Analyze", exact: true }).click();
  await page.getByRole("alert").getByText("Enter an HTTPS URL").waitFor();
  await page.getByLabel("Website URL").fill("https://example.com");
  await page.getByRole("tablist", { name: "Model provider" }).waitFor();
  page.once("dialog", (dialog) => dialog.accept());
  await page.getByRole("button", { name: "Analyze", exact: true }).click();
  await page.getByRole("status").getByText(/Agent is browsing|Analyzing with/).waitFor();
  await page
    .getByRole("complementary", { name: "Design inspector" })
    .getByRole("heading", { name: "example.com" })
    .waitFor();
  await page.getByText("Design analysis saved").waitFor();
  assert(Number(await page.locator(".toast").evaluate((element) => getComputedStyle(element).zIndex)) > Number(await page.locator(".inspector-backdrop").evaluate((element) => getComputedStyle(element).zIndex)));
  assert.equal(await page.locator(".gallery").evaluate((element) => getComputedStyle(element).justifyContent), "center");
  const inspector = page.getByRole("complementary", { name: "Design inspector" });
  const initialInspectorBounds = await inspector.boundingBox();
  assert(initialInspectorBounds && Math.abs(initialInspectorBounds.x + initialInspectorBounds.width / 2 - 450) < 2);
  assert(initialInspectorBounds && initialInspectorBounds.height <= 620 * 0.88 + 1);
  assert(initialInspectorBounds && initialInspectorBounds.height >= 620 * 0.88 - 1);
  const previewBounds = await page.locator(".inspector .preview.large").boundingBox();
  assert(previewBounds && previewBounds.width <= 560 && previewBounds.height <= 320);
  assert.equal(await page.locator(".inspector .preview.large img").evaluate((element) => getComputedStyle(element).objectFit), "contain");
  await page.getByRole("button", { name: "Prompt", exact: true }).click();
  assert.equal(await page.locator(".handoff-switch").count(), 0);
  assert.equal(await page.getByRole("button", { name: "Chat prompt" }).count(), 0);
  assert.equal(await page.getByRole("button", { name: "DESIGN.md" }).count(), 0);
  await page.getByRole("button", { name: "Overview", exact: true }).click();
  await page.locator(".inspector-backdrop").click({ position: { x: 4, y: 4 } });
  await inspector.waitFor({ state: "hidden" });
  const cardTitle = page.locator(".card-info strong").first();
  assert.equal(await cardTitle.evaluate((element) => getComputedStyle(element).textAlign), "center");
  assert.equal(await cardTitle.evaluate((element) => getComputedStyle(element).color), "rgb(29, 29, 31)");
  assert.equal(await page.locator(".favorite").count(), 0);
  await cardTitle.dblclick();
  const inlineRename = page.getByRole("textbox", { name: "Rename example.com" });
  await inlineRename.fill("Example Landing");
  await inlineRename.press("Enter");
  await page.locator(".card-info strong", { hasText: "Example Landing" }).waitFor();
  await page.locator(".card-menu summary").click({ force: true });
  await page.getByRole("button", { name: "Rename", exact: true }).click();
  const menuRename = page.getByRole("textbox", { name: "Rename Example Landing" });
  await menuRename.fill("Renamed from menu");
  await menuRename.press("Enter");
  await page.locator(".card-info strong", { hasText: "Renamed from menu" }).waitFor();
  await page.locator(".card-open").first().click({ force: true });
  await inspector.waitFor();
  const bounds = await inspector.boundingBox();
  assert(bounds && bounds.x + bounds.width <= 900);
  assert(bounds && Math.abs(bounds.x + bounds.width / 2 - 450) < 2);
  await page.locator(".inspector-backdrop").click({ position: { x: 4, y: 4 } });
  await inspector.waitFor({ state: "hidden" });
  await page.getByRole("button", { name: "Capture", exact: true }).click();
  await page.getByRole("dialog").waitFor();
  await page.getByRole("tablist", { name: "Model provider" }).waitFor();
  const modelPicker = page.getByRole("tabpanel", { name: "ChatGPT models" });
  await modelPicker.waitFor();
  assert.equal(await modelPicker.getByRole("button").count(), 1);
  await modelPicker.getByRole("button", { name: /GPT-6-Luna/ }).click();
  assert.equal(await modelPicker.getByRole("button", { name: /GPT-6-Luna/ }).getAttribute("aria-pressed"), "true");
  await page.keyboard.press("Escape");
  await page.getByRole("dialog").waitFor({ state: "hidden" });
  await page.locator(".card-open").first().click({ force: true });
  await inspector.waitFor();
  await page.getByRole("button", { name: "Edit", exact: true }).click();
  await page.getByLabel("Notes").fill("Written in the mock browser test.");
  await page.getByRole("button", { name: "Save changes" }).click();
  await page.getByText("Written in the mock browser test.").waitFor();
  await page.getByRole("button", { name: "Download", exact: true }).click();
  await page.getByText("DESIGN.md downloaded").waitFor();
  await page.keyboard.press("Control+k");
  assert(
    await page
      .getByLabel("Search your library")
      .evaluate((element) => element === document.activeElement),
  );
  await page.getByLabel("Search your library").fill("missing");
  await page.getByRole("heading", { name: "No matching references" }).waitFor();
  await page.getByRole("button", { name: "Settings", exact: true }).click();
  await page.getByRole("heading", { name: "Settings", exact: true }).waitFor();
  await page.getByRole("heading", { name: "Your library" }).waitFor();
  await page.getByRole("button", { name: /Connections/ }).waitFor();
  await page.getByRole("button", { name: "Dark", exact: true }).click();
  assert.equal(await page.locator("html").getAttribute("data-theme"), "dark");
  await page.locator(".settings").evaluate((element) => {
    element.scrollTop = element.scrollHeight;
  });
  await page.getByRole("button", { name: /Connections/ }).click();
  await page.getByRole("heading", { name: "Connect your tools" }).waitFor();
  assert.equal(await page.locator(".settings").evaluate((element) => element.scrollTop), 0);
  for (const name of ["Codex", "Claude Code", "GitHub Copilot", "ChatGPT", "Claude"]) {
    await page.getByRole("heading", { name, exact: true }).waitFor();
  }
  await page.getByText("Connected · analysis unavailable").first().waitFor();
  assert.equal(await page.locator(".provider-logo-frame.copilot img").count(), 2);
  assert.equal(await page.locator(".copilot-dark-logo").evaluate((element) => getComputedStyle(element).display), "block");
  assert.equal(
    await page.evaluate(() => document.documentElement.scrollWidth),
    900,
  );
  console.log(
    "PASS Browser UI with mock IPC: empty, toolbar and keyboard capture, Escape, error, link, edit, export, search, dark theme, 900px viewport with inspector",
  );
} finally {
  await browser?.close();
  vite.kill();
}
