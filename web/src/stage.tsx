import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { ArrowDownToLine, LayoutGrid, Plus, Search, Settings2, Star, X } from "lucide-react";
import { GALLERY, STORIES, type StepId, type Story } from "./library";
import "./stage.css";

const BEATS = [
  { id: "gallery", until: 1400, caption: "The library stays on this Mac." },
  { id: "to-capture", until: 2400, caption: "Capture a reference." },
  { id: "open-capture", until: 3200, caption: "Choose the screenshot." },
  { id: "image", until: 4100, caption: "The image stays on this Mac." },
  { id: "measure", until: 5100, caption: "Color is measured, not invented." },
  { id: "type", until: 10400, caption: "Write the guidance an agent should follow." },
  { id: "to-save", until: 11200, caption: "Save it into the library." },
  { id: "saving", until: 12200, caption: "Saved on this Mac." },
  { id: "open-inspector", until: 13600, caption: "Open the reference." },
  { id: "to-download", until: 14600, caption: "Hand the agent a DESIGN.md." },
  { id: "handoff", until: 17800, caption: "The agent receives a specification." },
  { id: "close", until: 19000, caption: "Ready for the next reference." },
] as const;

type BeatId = (typeof BEATS)[number]["id"];
const LOOP = BEATS[BEATS.length - 1].until;
const PRESS = new Set<BeatId>(["to-capture", "to-save", "to-download"]);
const DIALOG = new Set<BeatId>(["open-capture", "image", "measure", "type", "to-save"]);
const INSPECTOR = new Set<BeatId>(["open-inspector", "to-download", "handoff"]);

const SCENE_BEAT: Record<StepId, BeatId> = {
  capture: "to-capture",
  guide: "type",
  handoff: "to-download",
};

type Seek = { storyId: string; at: number; hold?: boolean };
const listeners = new Set<(seek: Seek) => void>();

export function atBeat(id: BeatId) {
  const index = BEATS.findIndex((beat) => beat.id === id);
  return index <= 0 ? 0 : BEATS[index - 1].until + 30;
}

export function seekStage(seek: Seek) {
  listeners.forEach((listen) => listen(seek));
}

export function seekStep(step: StepId, storyId: string) {
  seekStage({ storyId, at: atBeat(SCENE_BEAT[step]) });
  document.querySelector(".demo-tray")?.scrollIntoView({ behavior: "smooth", block: "center" });
}

type Hold = { story: Story; at: number; until: number };

export function Play({ onStory }: { onStory: (story: Story) => void }) {
  const frameRef = useRef<HTMLDivElement>(null);
  const trayRef = useRef<HTMLDivElement>(null);
  const elapsedRef = useRef(0);
  const indexRef = useRef(0);
  const holdRef = useRef<Hold | null>(null);
  const onStoryRef = useRef(onStory);
  onStoryRef.current = onStory;
  const [, setFrame] = useState(0);
  const [scale, setScale] = useState(1);
  const [cursor, setCursor] = useState({ x: 46, y: 42 });
  const [reduced, setReduced] = useState(false);

  useEffect(() => {
    const media = window.matchMedia("(prefers-reduced-motion: reduce)");
    const apply = () => {
      setReduced(media.matches);
      if (media.matches) {
        elapsedRef.current = atBeat("open-inspector");
        setFrame((value) => value + 1);
      }
    };
    apply();
    media.addEventListener("change", apply);
    return () => media.removeEventListener("change", apply);
  }, []);

  useEffect(() => {
    const onSeek = (seek: Seek) => {
      const story = GALLERY.find((item) => item.id === seek.storyId) ?? STORIES[0];
      const playIndex = STORIES.findIndex((item) => item.id === story.id);
      if (playIndex >= 0) indexRef.current = playIndex;
      elapsedRef.current = seek.at;
      holdRef.current = seek.hold
        ? { story, at: seek.at, until: performance.now() + 7000 }
        : null;
      onStoryRef.current(story);
      setFrame((value) => value + 1);
    };
    listeners.add(onSeek);
    return () => {
      listeners.delete(onSeek);
    };
  }, []);

  useEffect(() => {
    if (reduced) return;
    let raf = 0;
    let last = performance.now();
    const loop = (now: number) => {
      const dt = Math.min(34, now - last);
      last = now;
      if (holdRef.current && now >= holdRef.current.until) holdRef.current = null;
      if (!holdRef.current) {
        elapsedRef.current += dt;
        if (elapsedRef.current >= LOOP) {
          elapsedRef.current = 0;
          indexRef.current = (indexRef.current + 1) % STORIES.length;
          onStoryRef.current(STORIES[indexRef.current]);
        }
      }
      setFrame((value) => (value + 1) % 1_000_000);
      raf = requestAnimationFrame(loop);
    };
    raf = requestAnimationFrame(loop);
    return () => cancelAnimationFrame(raf);
  }, [reduced]);

  useEffect(() => {
    const tray = trayRef.current;
    if (!tray) return;
    const apply = () => setScale(Math.min(1, (tray.clientWidth - 8) / 1000));
    apply();
    const observer = new ResizeObserver(apply);
    observer.observe(tray);
    return () => observer.disconnect();
  }, []);

  const hold = holdRef.current;
  const story = hold?.story ?? STORIES[indexRef.current];
  const elapsed = hold?.at ?? elapsedRef.current;
  const beat = BEATS.find((item) => elapsed < item.until) ?? BEATS[BEATS.length - 1];
  const beatStart = startOf(beat.id);
  const pressing = PRESS.has(beat.id) && beat.until - elapsed < 260;
  const showDialog = DIALOG.has(beat.id);
  const showInspector = INSPECTOR.has(beat.id);
  const showImage = beat.id !== "open-capture" && showDialog;
  const showSwatches = ["measure", "type", "to-save"].includes(beat.id) || showInspector;
  const typed = take(story.prompt, elapsed, startOf("type"), startOf("to-save") - startOf("type") - 240);
  const file = designFile(story);
  const fileText = beat.id === "handoff" ? take(file, elapsed, startOf("handoff"), 1400) : "";
  const aim = aimFor(beat.id);

  useLayoutEffect(() => {
    const frameEl = frameRef.current;
    if (!frameEl) return;
    const target = frameEl.querySelector<HTMLElement>(`[data-aim="${aim}"]`);
    if (!target) return;
    const box = frameEl.getBoundingClientRect();
    const rect = target.getBoundingClientRect();
    setCursor({
      x: ((rect.left + rect.width / 2 - box.left) / box.width) * 100,
      y: ((rect.top + Math.min(rect.height * 0.42, 28) - box.top) / box.height) * 100,
    });
  }, [aim, story.id, showDialog, showInspector]);

  return (
    <div className="demo-tray" ref={trayRef}>
      <div className="demo-fit" style={{ height: Math.round(560 * scale) }}>
        <section
          className="demo-window"
          ref={frameRef}
          style={{ transform: `scale(${scale})` }}
          aria-label={`${story.title}. ${beat.caption}`}
        >
          <span className="demo-rest" data-aim="rest" />
          <header className="demo-top">
            <span className="demo-lights" aria-hidden="true"><i /><i /><i /></span>
            <p className="demo-brand">OpenYourDesign</p>
            <div className="demo-nav" aria-hidden="true">
              <span className="is-on"><LayoutGrid size={14} /> Gallery</span>
              <span><Star size={14} /> Favorites</span>
              <span><Settings2 size={14} /> Settings</span>
            </div>
            <div className="demo-actions">
              <div className="demo-search">
                <Search size={14} />
                <span>Search library</span>
                <kbd>⌘K</kbd>
              </div>
              <button
                type="button"
                className={pressing && aim === "capture" ? "is-down" : ""}
                data-aim="capture"
                onClick={() => seekStage({ storyId: story.id, at: atBeat("open-capture"), hold: true })}
              >
                <Plus size={15} /> Capture
              </button>
            </div>
          </header>
          <div className={`demo-gallery ${showDialog || showInspector ? "is-dim" : ""}`}>
            {GALLERY.map((item) => (
              <button
                key={item.id}
                type="button"
                className={`demo-card ${item.id === story.id && elapsed >= startOf("saving") ? "is-hot" : ""}`}
                data-aim={`card-${item.id}`}
                aria-label={item.title}
                onClick={() => seekStage({ storyId: item.id, at: atBeat("open-inspector"), hold: true })}
              >
                <img src={item.image} alt="" />
                <span>{item.title}</span>
              </button>
            ))}
          </div>
          <footer>Stored on this device</footer>

          {showDialog && (
            <div className="demo-shade">
              <section className="demo-dialog" key={story.id} aria-label="Add a reference">
                <header>
                  <strong>Add a reference</strong>
                  <X size={16} />
                </header>
                {showImage ? (
                  <img className="demo-shot" data-aim="shot" src={story.image} alt="" />
                ) : (
                  <div className="demo-drop" data-aim="shot">Choose a reference image</div>
                )}
                {showImage && <p className="demo-file">{story.id}.png</p>}
                {showSwatches && (
                  <div className="demo-swatches" aria-label="Observed palette">
                    {story.palette.map((color, index) => (
                      <i key={color} style={{ background: color, animationDelay: `${index * 70}ms` }} />
                    ))}
                  </div>
                )}
                {showImage && (
                  <div className="demo-field" data-aim="field">
                    {typed}
                    {beat.id === "type" && <span className="demo-caret" />}
                  </div>
                )}
                <div className="demo-dialog-bar">
                  <button
                    type="button"
                    data-aim="save"
                    className={pressing && aim === "save" ? "is-down" : ""}
                    onClick={() => seekStage({ storyId: story.id, at: atBeat("saving"), hold: true })}
                  >
                    Save
                  </button>
                </div>
              </section>
            </div>
          )}

          {showInspector && (
            <div className="demo-shade">
              <section className="demo-inspector" key={story.id} aria-label={story.title}>
                <header>
                  <strong>{story.title}</strong>
                  <button type="button" aria-label="Close" onClick={() => seekStage({ storyId: story.id, at: atBeat("close") })}>
                    <X size={16} />
                  </button>
                </header>
                <div className="demo-inspector-body">
                  <img src={story.image} alt="" />
                  <div className="demo-tabs" aria-hidden="true">
                    <span className={beat.id === "handoff" ? "" : "is-on"}>Overview</span>
                    <span className={beat.id === "handoff" ? "is-on" : ""}>Prompt</span>
                  </div>
                  {beat.id === "handoff" ? (
                    <pre>{fileText}</pre>
                  ) : (
                    <>
                      <h2 data-aim="detail">{story.title}</h2>
                      <p>{story.summary}</p>
                      <div className="demo-swatches">
                        {story.palette.map((color) => <i key={color} style={{ background: color }} />)}
                      </div>
                    </>
                  )}
                </div>
                <div className="demo-inspector-bar">
                  <button
                    type="button"
                    data-aim="download"
                    className={beat.id === "handoff" || (pressing && aim === "download") ? "is-down" : ""}
                    onClick={() => seekStage({ storyId: story.id, at: atBeat("handoff"), hold: true })}
                  >
                    <ArrowDownToLine size={14} /> Download
                  </button>
                  {beat.id === "handoff" && elapsed - beatStart > 500 && <span className="demo-status">DESIGN.md downloaded</span>}
                </div>
              </section>
            </div>
          )}

          {!reduced && (
            <div
              className={`demo-cursor ${pressing ? "is-down" : ""}`}
              style={{ left: `${cursor.x}%`, top: `${cursor.y}%` }}
              aria-hidden="true"
            >
              <svg viewBox="0 0 24 24" width="22" height="22">
                <path d="M5.2 2.2 5.2 18.2 9.4 14.3 12.5 20.4 14.8 19.3 11.7 13.2 17.6 13.1Z" />
              </svg>
            </div>
          )}
          {pressing && <span className="demo-ripple" style={{ left: `${cursor.x}%`, top: `${cursor.y}%` }} />}
          {beat.id === "saving" && <p className="demo-toast">Saved to this Mac</p>}
        </section>
      </div>
      <p className="demo-caption">
        <i />
        {story.title}. {beat.caption}
      </p>
      <div className="demo-switch" role="tablist" aria-label="Sample references">
        {STORIES.map((item) => (
          <button
            key={item.id}
            type="button"
            aria-pressed={item.id === story.id}
            onClick={() => seekStage({ storyId: item.id, at: atBeat("to-capture") })}
          >
            {item.title}
          </button>
        ))}
      </div>
    </div>
  );
}

function startOf(id: BeatId) {
  const index = BEATS.findIndex((beat) => beat.id === id);
  return index <= 0 ? 0 : BEATS[index - 1].until;
}

function aimFor(beat: BeatId) {
  if (beat === "gallery" || beat === "close") return "rest";
  if (beat === "to-capture" || beat === "open-capture") return "capture";
  if (beat === "image" || beat === "measure") return "shot";
  if (beat === "type") return "field";
  if (beat === "to-save" || beat === "saving") return "save";
  if (beat === "open-inspector") return "detail";
  return "download";
}

function take(text: string, elapsed: number, start: number, duration: number) {
  if (elapsed <= start) return "";
  const progress = Math.min(1, (elapsed - start) / duration);
  return text.slice(0, Math.max(1, Math.ceil(progress * text.length)));
}

function designFile(story: Story) {
  return `---
name: ${story.title}
colors:
  primary: "${story.palette[0]}"
---

# ${story.title}

${story.summary}

${story.prompt}
`;
}
