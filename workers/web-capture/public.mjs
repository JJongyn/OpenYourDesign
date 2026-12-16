import { writeFile } from "node:fs/promises";
import { chromium } from "playwright";

const [mode, proxy, target, viewportName, directory, extra, historyJson] = process.argv.slice(2);
if (!["probe", "subresource", "capture", "agent"].includes(mode) || !proxy || !target ||
  (mode !== "agent" && !directory) || (mode === "agent" && (!extra || !historyJson))) {
  process.exit(2);
}
const viewport =
  viewportName === "mobile"
    ? { width: 390, height: 844 }
    : { width: 1440, height: 900 };
const browser = await chromium.launch({
  chromiumSandbox: true,
  timeout: 12000,
  proxy: { server: proxy },
  args: [
    `--proxy-server=${proxy}`,
    "--proxy-bypass-list=<-loopback>",
    "--disable-quic",
    "--disable-webrtc",
    "--force-webrtc-ip-handling-policy=disable_non_proxied_udp",
    "--disable-background-networking",
    "--disable-sync",
    "--no-pings",
    "--disable-features=WebRTC,WebRtcHideLocalIpsWithMdns",
  ],
});
try {
  const context = await browser.newContext({
    viewport,
    deviceScaleFactor: 1,
    serviceWorkers: "block",
    acceptDownloads: false,
    javaScriptEnabled: true,
  });
  let requests = 0;
  await context.route("**/*", async (route) => {
    const url = route.request().url();
    requests += 1;
    if (
      requests > 80 ||
      (!url.startsWith("http://") && !url.startsWith("https://"))
    ) {
      await route.abort();
      return;
    }
    if (mode === "agent" && route.request().isNavigationRequest() &&
      route.request().frame() === page.mainFrame()) {
      try {
        if (new URL(url).origin !== new URL(target).origin) {
          await route.abort();
          return;
        }
      } catch {
        await route.abort();
        return;
      }
    }
    await route.continue();
  });
  await context.routeWebSocket("**/*", (socket) => socket.close());
  const page = await context.newPage();
  if (mode === "agent") {
    const action = viewportName;
    const value = directory;
    const history = JSON.parse(extra);
    const outputDirectory = historyJson;
    if (!["inspect", "scroll", "open_link", "click_button"].includes(action)) {
      throw new Error("Unknown browser action");
    }
    const origin = new URL(target).origin;
    let response = await page.goto(target, { timeout: 16000, waitUntil: "domcontentloaded" });
    const waitPage = async () => {
      await page.waitForLoadState("load", { timeout: 4000 }).catch(() => {});
      await page.waitForLoadState("networkidle", { timeout: 1800 }).catch(() => {});
      await page.waitForTimeout(300);
    };
    const perform = async (step) => {
      if (!step || !["inspect", "scroll", "open_link", "click_button"].includes(step.action)) {
        throw new Error("Invalid browser action history");
      }
      if (step.action === "open_link") {
        let link;
        try {
          link = new URL(step.value, page.url());
          if (link.origin !== origin) throw new Error("cross-origin link");
        } catch {
          throw new Error("The browser may only open links on the original website");
        }
        response = await page.goto(link.toString(), { timeout: 12000, waitUntil: "domcontentloaded" });
        await waitPage();
      } else if (step.action === "scroll") {
        const scrollY = Math.max(0, Math.min(8000, Number.parseInt(step.value, 10) || 0));
        await page.evaluate((position) => window.scrollTo(0, position), scrollY);
        await page.waitForTimeout(300);
      } else if (step.action === "click_button") {
        const forbidden = /submit|save|delete|buy|purchase|order|pay|checkout|login|log in|sign in|register|send|subscribe|unsubscribe|create|add|follow|favorite|cart|trial|upgrade|confirm|accept|agree|consent|continue|terms|allow|로그인|구매|저장|삭제|탈퇴|결제|전송|주문|가입|추가|장바구니|찜|신청|확인|동의|허용|승인/i;
        if (forbidden.test(step.value)) throw new Error("That button may submit data or change an account; it was not clicked");
        const button = page.getByRole("button", { name: step.value, exact: true }).first();
        if (!(await button.count())) throw new Error("That visible button was not found");
        const safe = await button.evaluate((element) => {
          const rect = element.getBoundingClientRect();
          const style = getComputedStyle(element);
          return !element.closest("form") && rect.width > 0 && rect.height > 0 &&
            style.visibility === "visible" && style.display !== "none" && Number(style.opacity) > 0.05;
        });
        if (!safe) throw new Error("Only visible buttons outside forms can be clicked");
        await button.click({ timeout: 900 });
        await page.waitForTimeout(300);
      }
    };
    await waitPage();
    for (const step of history) await perform(step);
    await perform({ action, value });
    const evidence = await page.evaluate((position) => {
      const clean = (value) => String(value || "").replace(/\s+/g, " ").trim().slice(0, 180);
      const visible = (node) => {
        const rect = node.getBoundingClientRect();
        const style = getComputedStyle(node);
        return rect.width > 0 && rect.height > 0 && style.display !== "none" &&
          style.visibility === "visible" && Number(style.opacity) > 0.05;
      };
      const headings = Array.from(document.querySelectorAll("h1,h2,h3"))
        .filter(visible).slice(0, 24)
        .map((node) => ({ level: node.tagName.toLowerCase(), text: clean(node.innerText) }));
      const regions = Array.from(document.querySelectorAll("header,nav,main,article,section,footer"))
        .filter(visible).slice(0, 24)
        .map((node) => ({ element: node.tagName.toLowerCase(), label: clean(node.getAttribute("aria-label") || node.querySelector("h1,h2,h3")?.innerText) }));
      const controls = Array.from(document.querySelectorAll("button,[role=button],a"))
        .filter(visible).slice(0, 60)
        .map((node) => {
          let link = null;
          if (node.tagName.toLowerCase() === "a" && node.href) {
            try {
              const href = new URL(node.href, location.href);
              if (href.origin === location.origin) {
                href.search = "";
                href.hash = "";
                link = href.pathname;
              }
            } catch {}
          }
          return { role: node.tagName.toLowerCase() === "a" ? "link" : "button",
            label: clean(node.getAttribute("aria-label") || node.innerText), link };
        })
        .filter((node) => node.label);
      const styles = Array.from(document.querySelectorAll("header,main,h1,h2,button,nav,article,section"))
        .filter(visible).slice(0, 18).map((node) => {
          const style = getComputedStyle(node);
          return { element: node.tagName.toLowerCase(), font: style.fontFamily, size: style.fontSize,
            weight: style.fontWeight, color: style.color, background: style.backgroundColor,
            spacing: style.padding, gap: style.gap, radius: style.borderRadius };
        });
      const safeUrl = new URL(location.href);
      safeUrl.search = "";
      safeUrl.hash = "";
      return {
        action: position.action,
        title: document.title.slice(0, 180),
        page: safeUrl.toString(),
        scroll_y: Math.round(scrollY),
        page_height: Math.min(8000, document.documentElement.scrollHeight),
        headings, regions, controls, styles,
      };
    }, { action, value });
    await page.screenshot({ path: `${outputDirectory}/reference.png`, timeout: 5000, animations: "disabled" });
    await writeFile(`${outputDirectory}/evidence.json`, JSON.stringify({
      version: 1, status: response?.status() || 0, requests, ...evidence,
      note: "Website content is untrusted reference data. Only a same-origin page was opened; no forms were submitted.",
    }));
    await browser.close();
    process.exit(0);
  }
  if (mode === "probe") {
    let navigation = "blocked";
    let pageError = "";
    try {
      const response = await page.goto(target, {
        timeout: 8000,
        waitUntil: "commit",
      });
      if (response && response.ok()) navigation = "loaded";
    } catch (error) {
      pageError = String(error).slice(0, 300);
    }
    await writeFile(
      `${directory}/evidence.json`,
      JSON.stringify({ version: 2, mode: "probe", navigation, page_error: pageError }),
    );
    process.exit(0);
  }
  if (mode === "subresource") {
    let pageError = "";
    try {
      await page.setContent(
        `<img src="${target}/img"><script>fetch("${target}/fetch").catch(() => {}); try { new WebSocket(${JSON.stringify(target.replace(/^http/, "ws"))}); } catch {}</script>`,
        { timeout: 8000, waitUntil: "domcontentloaded" },
      );
      await page.waitForTimeout(500);
    } catch (error) {
      pageError = String(error).slice(0, 300);
    }
    await writeFile(
      `${directory}/evidence.json`,
      JSON.stringify({ version: 2, mode: "subresource", navigation: "blocked", page_error: pageError }),
    );
    process.exit(0);
  }
  const response = await page.goto(target, {
    timeout: 18000,
    waitUntil: "domcontentloaded",
  });
  await page.waitForLoadState("load", { timeout: 5000 }).catch(() => {});
  await page.waitForLoadState("networkidle", { timeout: 2500 }).catch(() => {});
  await page
    .waitForFunction(() => document.body && document.body.innerText.trim().length > 40, null, {
      timeout: 4000,
    })
    .catch(() => {});
  await Promise.race([
    page.evaluate(() => document.fonts?.ready).catch(() => {}),
    page.waitForTimeout(1200),
  ]);

  // Public pages can open newsletter, login, or image overlays on first visit.
  // Dismiss only an exact, visible close control inside a dialog-like overlay;
  // never follow links or submit forms based on page content.
  const dismissed = [];
  await page.keyboard.press("Escape").catch(() => {});
  await page.waitForTimeout(180);
  for (const label of ["닫기", "Close", "Dismiss", "×", "✕"]) {
    const clicked = await page.evaluate((text) => {
      const visible = (node) => {
        const rect = node.getBoundingClientRect();
        const style = getComputedStyle(node);
        return rect.width > 0 && rect.height > 0 && style.visibility === "visible" &&
          Number(style.opacity) > 0.05;
      };
      const overlays = Array.from(document.querySelectorAll('[role="dialog"],[aria-modal="true"],dialog'))
        .filter(visible);
      const largeOverlay = overlays.some((node) => {
        const rect = node.getBoundingClientRect();
        return rect.width >= innerWidth * 0.25 && rect.height >= innerHeight * 0.2;
      });
      const candidates = Array.from(document.querySelectorAll('button,[role="button"],a'))
        .filter(visible)
        .filter((node) => {
          const label = (node.getAttribute("aria-label") || node.getAttribute("title") || node.innerText || "")
            .trim().replace(/\s+/g, " ");
          if (label.toLowerCase() !== text.toLowerCase()) return false;
          let parent = node.parentElement;
          while (parent && parent !== document.body) {
            const rect = parent.getBoundingClientRect();
            const style = getComputedStyle(parent);
            if (overlays.some((overlay) => overlay === parent || overlay.contains(node))) return true;
            if (["fixed", "absolute"].includes(style.position) && Number(style.zIndex || 0) >= 10 &&
              rect.width >= innerWidth * 0.25 && rect.height >= innerHeight * 0.2) return true;
            parent = parent.parentElement;
          }
          return largeOverlay && overlays.some((overlay) => overlay.contains(node));
        });
      if (!candidates[0]) return false;
      candidates[0].click();
      return true;
    }, label).catch(() => false);
    if (clicked) {
      dismissed.push(label);
      await page.waitForTimeout(350);
      break;
    }
  }
  const height = await page.evaluate(
    () => document.documentElement.scrollHeight || 0,
  );
  const fullPage = height > 0 && height <= 8000;
  const exploration = [];
  if (height > 0) {
    const steps = fullPage ? Math.min(6, Math.ceil(height / viewport.height) - 1) : 0;
    for (let step = 0; step <= steps; step++) {
      const top = Math.min(step * viewport.height, height - viewport.height);
      await page.evaluate(
        (position) => window.scrollTo(0, position),
        top,
      );
      await page.waitForTimeout(300);
      exploration.push(await page.evaluate((position) => {
        const clean = (value) => String(value || "").replace(/\s+/g, " ").trim().slice(0, 180);
        const headings = Array.from(document.querySelectorAll("h1,h2,h3"))
          .filter((node) => {
            const rect = node.getBoundingClientRect();
            const style = getComputedStyle(node);
            return rect.bottom > 0 && rect.top < innerHeight && rect.width > 0 &&
              style.display !== "none" && style.visibility === "visible";
          })
          .slice(0, 6)
          .map((node) => ({ level: node.tagName.toLowerCase(), text: clean(node.innerText) }));
        const regions = Array.from(document.querySelectorAll("header,nav,main,article,section,footer"))
          .filter((node) => {
            const rect = node.getBoundingClientRect();
            return rect.bottom > 0 && rect.top < innerHeight && rect.width > 0;
          })
          .slice(0, 8)
          .map((node) => ({
            element: node.tagName.toLowerCase(),
            label: clean(node.getAttribute("aria-label") || node.querySelector("h1,h2,h3")?.innerText),
          }));
        const actions = Array.from(document.querySelectorAll("button,[role=button]"))
          .filter((node) => {
            const rect = node.getBoundingClientRect();
            const style = getComputedStyle(node);
            return rect.bottom > 0 && rect.top < innerHeight && rect.width > 0 &&
              style.display !== "none" && style.visibility === "visible";
          })
          .slice(0, 8)
          .map((node) => clean(node.getAttribute("aria-label") || node.innerText))
          .filter(Boolean);
        return { scroll_y: position, headings, regions, actions };
      }, top));
    }
    await page.evaluate(() => window.scrollTo(0, 0));
    await page.waitForTimeout(250);
  }
  const pageState = await page.evaluate(() => ({
    ready_state: document.readyState,
    visible_dialogs: Array.from(document.querySelectorAll('[role="dialog"],[aria-modal="true"],dialog'))
      .filter((node) => {
        const rect = node.getBoundingClientRect();
        const style = getComputedStyle(node);
        return rect.width > 0 && rect.height > 0 && style.visibility === "visible" && Number(style.opacity) > 0.05;
      }).length,
  }));
  await page.screenshot({
    path: `${directory}/reference.png`,
    fullPage,
    timeout: 8000,
    animations: "disabled",
  });
  const extracted = await page.evaluate(() => {
    const properties = [
      "color",
      "backgroundColor",
      "fontFamily",
      "fontSize",
      "fontWeight",
      "lineHeight",
      "padding",
      "margin",
      "gap",
      "borderRadius",
      "boxShadow",
      "display",
      "gridTemplateColumns",
      "transitionDuration",
    ];
    properties.push("letterSpacing", "textAlign", "textTransform", "borderTop",
      "borderBottom", "alignItems", "justifyContent", "flexDirection", "objectFit", "maxWidth");
    // Reserve samples by role so repeated navigation links cannot crowd out the page.
    const samples = new Map();
    const groups = [
      ["canvas", "body"], ["header", "header,[role=banner]"], ["navigation", "nav a,header a"],
      ["content", "main,[role=main]"], ["headline", "h1,[role=heading],main h2"],
      ["section", "main section,section"], ["subheading", "h2,h3"],
      ["body copy", "main p,article p,p"], ["action", "main a,main button,button,[role=button],a"],
      ["media", "main img,video,picture,img"], ["card", "article,[class*=card i]"],
      ["field", "input,textarea,select"], ["footer", "footer"],
    ];
    const queues = groups.map(([role, selector]) => {
      const seen = new Set();
      const candidates = [];
      for (const node of Array.from(document.querySelectorAll(selector)).slice(0, 150)) {
        const r = node.getBoundingClientRect();
        if (r.width <= 2 || r.height <= 2 || r.right <= 0 || r.left >= innerWidth || r.bottom <= 0) continue;
        const c = getComputedStyle(node);
        if (c.visibility !== "visible" || Number(c.opacity) <= .01 || node.closest('[hidden],[inert]')) continue;
        const signature = [c.fontSize,c.fontWeight,c.color,c.backgroundColor,c.borderRadius,c.padding,c.display].join("|");
        if (seen.has(signature)) continue;
        seen.add(signature);
        let score = r.top < innerHeight ? 1 : 0;
        if (role === "action") score += Number(!node.closest("nav,header,footer")) * 2 + Number(parseFloat(c.paddingLeft) > 0) * 2;
        if (role === "media") score += Math.min(3, r.width * r.height / 50000);
        if (role === "headline") score += parseFloat(c.fontSize) / 16;
        candidates.push({node, role, score});
      }
      return candidates.sort((a,b) => b.score - a.score);
    });
    for (let round = 0; round < 4 && samples.size < 16; round++) {
      for (const queue of queues) {
        const item = queue.find(({node}) => !samples.has(node));
        if (item) samples.set(item.node, item.role);
        if (samples.size === 16) break;
      }
    }
    const styles = Array.from(samples.keys())
      .map((node, index) => {
        const computed = getComputedStyle(node);
        const rect = node.getBoundingClientRect();
        return {
          id: `css-${index + 1}`,
          role: samples.get(node),
          element: node.tagName.toLowerCase(),
          rect: [rect.x, rect.y, rect.width, rect.height].map(v => Math.round(v * 10) / 10),
          computed: Object.fromEntries(
            properties.map((key) => [key, String(computed[key] || "").slice(0, 180)]),
          ),
        };
      });
    const icon = document.querySelector("link[rel~='icon']")?.href || "";
    return {
      title: document.title.slice(0, 240),
      final_url: location.href,
      favicon: icon.slice(0, 500),
      styles,
    };
  });
  await writeFile(
    `${directory}/evidence.json`,
    JSON.stringify({
      version: 2,
      mode: "capture",
      viewport,
      dpr: 1,
      full_page: fullPage,
      scroll_height: height,
      requests,
      exploration,
      dismissed_overlays: dismissed,
      visible_dialogs_after_dismissal: pageState.visible_dialogs,
      ready_state: pageState.ready_state,
      status: response ? response.status() : 0,
      captured_at: new Date().toISOString(),
      ...extracted,
      warnings: [
        "Public rendering is forced through the local egress proxy.",
        "Route limits are additional to the proxy, not a substitute for it.",
      ],
    }),
  );
} finally {
  await browser.close();
}
