import { chromium } from "playwright";
const browser = await chromium.launch({ chromiumSandbox: true });
const page = await browser.newPage({ viewport: { width: 800, height: 540 } });
const frame = (background, foreground, body) =>
  `<!doctype html><style>*{box-sizing:border-box}body{margin:0;padding:36px;background:${background};color:${foreground};font:16px Arial}h1{font-size:86px;line-height:.9;margin:68px 0 20px;letter-spacing:-.075em}small{font-size:11px;letter-spacing:.2em;text-transform:uppercase}.side{position:absolute;right:36px;top:64px;width:42%;height:410px}</style>${body}`;
const shots = {
  botanical: frame(
    "#eee9d8",
    "#39482f",
    `<small>Naturalist press · Volume 04</small><h1 style="font-family:Georgia;font-weight:normal">Botanical<br>fieldnotes.</h1><p>A record of quiet growth.</p><div class="side" style="background:radial-gradient(ellipse at top,#95976d,#263a25);overflow:hidden"><svg viewBox="0 0 310 400" width="100%" height="100%"><path d="M130 420Q160 260 210 35" fill="none" stroke="#dbd8a9" stroke-width="3"/>${Array.from({ length: 10 }, (_, i) => `<ellipse cx="${i % 2 ? 192 : 134}" cy="${82 + i * 29}" rx="22" ry="62" fill="${i % 2 ? "#aab48b" : "#c8cca0"}" transform="rotate(${i % 2 ? 58 : -48} ${i % 2 ? 192 : 134} ${82 + i * 29})"/>`).join("")}</svg></div>`,
  ),
  forma: frame(
    "#e7e5dc",
    "#31312c",
    `<small>Forma objects · Edition No. 02</small><h1>Objects<br>of use.</h1><p>Designed for ordinary rituals.</p><p>────────────</p><div class="side" style="background:#d3d0c3;display:grid;place-items:center"><div style="height:70%;width:50%;background:linear-gradient(105deg,#8d6852,#d2b89c 40%,#73543e);border-radius:32% 32% 43% 43% / 17% 17% 70% 70%;box-shadow:30px 26px 52px #77655188"></div></div>`,
  ),
  after: frame(
    "#171b19",
    "#e5eae4",
    `<small style="color:#a5cd99">After hours &nbsp; / &nbsp; Overview</small><h1 style="font-size:64px;margin-top:48px">Activity</h1><p style="color:#b0bbb3">This week &nbsp; · &nbsp; All sources</p><div style="position:absolute;inset:230px 36px 36px;background:#202722;border:1px solid #435047;padding:32px;display:flex;align-items:end;gap:13px">${[45, 63, 35, 77, 46, 53, 82, 70, 91, 64, 81, 98, 79, 93, 85, 99].map((h, i) => `<b style="flex:1;height:${h}%;border-radius:5px 5px 0 0;background:${i % 4 === 3 ? "#b8d8a3" : "#557660"}"></b>`).join("")}</div>`,
  ),
  ochre: frame(
    "#b98e60",
    "#302319",
    `<div style="position:absolute;inset:0;background:linear-gradient(132deg,#e3c598 0 36%,#c79b6b 36% 65%,#a97b58 65%);overflow:hidden"><div style="position:absolute;inset:21% 37% 24% 28%;border-radius:49% 51% 38% 37%;background:radial-gradient(at 27% 25%,#edc288,#a25b32 72%);box-shadow:48px 38px 42px #552f2f65"></div><div style="position:absolute;inset:50% 22% 13% 57%;border-radius:50%;background:radial-gradient(at 32% 22%,#ead1aa,#81583d);box-shadow:30px 24px 27px #61372f66"></div></div>`,
  ),
  sienna: frame(
    "#cb9d84",
    "#572f29",
    `<div style="position:absolute;inset:0;background:linear-gradient(115deg,#ddad8a,#a96b5a);display:flex;align-items:end;justify-content:center;gap:22px;padding:65px 58px">${[72, 99, 85].map((h, i) => `<div style="flex:1;height:${h}%;border-radius:110px 110px 2px 2px;background:linear-gradient(98deg,${["#b87961", "#a45e51", "#c68973"][i]},#653c34);border:10px solid #c38872;box-shadow:12px 14px 27px #6b3c3455"></div>`).join("")}</div>`,
  ),
  geometry: frame(
    "#cbd6d7",
    "#2c4961",
    `<div style="position:absolute;inset:0;background:linear-gradient(140deg,#dfe6dd,#b3c1cc);overflow:hidden"><div style="position:absolute;width:290px;height:360px;left:200px;top:80px;background:linear-gradient(115deg,#8aaabc,#476783);border-radius:110px 15px 130px 48px;transform:rotate(26deg);box-shadow:50px 35px 55px #4b5d8170"></div><div style="position:absolute;width:230px;height:225px;left:390px;top:215px;background:radial-gradient(at 30% 27%,#d8e3da,#7e94a5);border-radius:50%;box-shadow:25px 22px 38px #465c7c55"></div></div>`,
  ),
};
try {
  for (const [name, html] of Object.entries(shots)) {
    await page.setContent(html);
    await page.screenshot({
      path: new URL(`${name}.png`, import.meta.url).pathname,
    });
    if (["botanical", "forma", "after"].includes(name)) {
      const { writeFile } = await import("node:fs/promises");
      await writeFile(new URL(`${name}.html`, import.meta.url), html);
    }
  }
} finally {
  await browser.close();
}
