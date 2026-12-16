import { readFile, writeFile } from "node:fs/promises";
import { chromium } from "playwright";

const fixtures = new Map([
  ["botanical", "botanical.html"],
  ["forma", "forma.html"],
  ["after", "after.html"],
]);
const [name, mode, directory] = process.argv.slice(2);
const file = fixtures.get(name);
if (!file || !["desktop", "mobile"].includes(mode) || !directory)
  process.exit(2);

const viewport =
  mode === "mobile"
    ? { width: 390, height: 844 }
    : { width: 1440, height: 900 };
const fixtureUrl = `https://fixture.invalid/${name}`;
const html = await readFile(
  new URL(`../../fixtures/${file}`, import.meta.url),
  "utf8",
);
const browser = await chromium.launch({
  chromiumSandbox: true,
  timeout: 8000,
  args: ["--disable-background-networking"],
});
try {
  const context = await browser.newContext({
    viewport,
    deviceScaleFactor: 1,
    serviceWorkers: "block",
    javaScriptEnabled: false,
    acceptDownloads: false,
  });
  await context.route("**/*", async (route) => {
    if (
      route.request().url() === fixtureUrl &&
      route.request().isNavigationRequest()
    ) {
      await route.fulfill({
        contentType: "text/html",
        body: html,
        headers: {
          "content-security-policy":
            "default-src 'none'; style-src 'unsafe-inline'; img-src data:",
        },
      });
    } else await route.abort();
  });
  await context.routeWebSocket("**/*", (socket) => socket.close());
  const page = await context.newPage();
  await page.goto(fixtureUrl, { waitUntil: "domcontentloaded", timeout: 5000 });
  const styles = await page.evaluate(() =>
    Array.from(
      document.querySelectorAll("body,h1,h2,p,small,header,button,a,div"),
    )
      .slice(0, 115)
      .filter((node) => {
        const r = node.getBoundingClientRect();
        return (
          r.width > 0 &&
          r.height > 0 &&
          r.left < innerWidth &&
          r.top < innerHeight &&
          r.bottom > 0 &&
          r.right > 0
        );
      })
      .slice(0, 32)
      .map((node, index) => {
        const c = getComputedStyle(node),
          r = node.getBoundingClientRect();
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
        return {
          id: `css-${index + 1}`,
          element: node.tagName.toLowerCase(),
          rect: [r.x, r.y, r.width, r.height],
          computed: Object.fromEntries(
            properties.map((key) => [key, c[key].slice(0, 200)]),
          ),
        };
      }),
  );
  await page.screenshot({
    path: `${directory}/reference.png`,
    timeout: 5000,
    animations: "disabled",
  });
  await writeFile(
    `${directory}/evidence.json`,
    JSON.stringify({
      version: 1,
      fixture: name,
      viewport,
      dpr: 1,
      captured_at: new Date().toISOString(),
      styles,
      warnings: [
        "Offline built-in fixture; computed values include default declarations.",
      ],
    }),
  );
} finally {
  await browser.close();
}
