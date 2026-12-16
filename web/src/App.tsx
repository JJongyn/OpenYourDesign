import { useState } from "react";
import { STEPS, STORIES, type Story } from "./library";
import { Play, seekStep } from "./stage";

export function App() {
  const [story, setStory] = useState<Story>(STORIES[0]);
  const [copied, setCopied] = useState(false);
  const command = "./scripts/mac.sh";

  function copy() {
    void navigator.clipboard.writeText(command).then(() => {
      setCopied(true);
      setTimeout(() => setCopied(false), 1600);
    });
  }

  return (
    <>
      <header className="nav">
        <a className="word" href="#top">OpenYourDesign</a>
        <nav className="nav-links" aria-label="Page">
          <a href="#how">How it works</a>
          <a href="#agent">For agents</a>
          <a href="#open">Open on Mac</a>
          <a className="pill" href="#open">Open the app</a>
        </nav>
      </header>
      <main id="top">
        <section className="hero">
          <h1>As agents improve, the design library that matters is your own.</h1>
          <p className="lede">Keep the references on your Mac. Hand the agent a DESIGN.md, not a folder of pictures.</p>
          <div className="hero-actions">
            <a className="pill" href="#open">Open on your Mac</a>
            <a className="ghost" href="#how">See how it works</a>
          </div>
          <Play onStory={setStory} />
        </section>

        <section className="band" id="how">
          <h2>Three moves. Then the agent can read it.</h2>
          <div className="grid3">
            {STEPS.map((item, index) => (
              <button className="card" key={item.id} onClick={() => seekStep(item.id, story.id)} style={{ textAlign: "left" }}>
                <strong>0{index + 1} {item.title}</strong>
                <p>{item.text}</p>
              </button>
            ))}
          </div>
        </section>

        <section className="band" id="agent">
          <h2>The agent receives a specification.</h2>
          <p className="lede" style={{ margin: "14px 0 0", color: "var(--muted)" }}>
            Sampled colors stay observations. Spacing, type, and components stay open until you write them.
          </p>
          <pre className="prompt" style={{ marginTop: 22 }}>{designPreview(story)}</pre>
        </section>

        <section className="band" id="open">
          <h2>Open it on your Mac.</h2>
          <p className="lede" style={{ margin: "14px 0 0", color: "var(--muted)" }}>
            There is no installer yet. This command checks for Node, Rust, and the Apple command line tools, then opens the window.
          </p>
          <div className="install">
            <code>{command}</code>
            <button className="pill" onClick={copy}>{copied ? "Copied" : "Copy"}</button>
          </div>
        </section>

        <section className="band" id="faq">
          <h2>Questions</h2>
          <div className="faq">
            <details open>
              <summary>Does this train a model on my taste?</summary>
              <p>No. The library stores references and the guidance you write. It does not train a taste model.</p>
            </details>
            <details>
              <summary>Where do the files live?</summary>
              <p>On your Mac, in the app library. This page is only a preview of that idea.</p>
            </details>
            <details>
              <summary>Do I need an AI account to start?</summary>
              <p>No. You can save a reference, write the guidance, and download DESIGN.md without one.</p>
            </details>
          </div>
        </section>
      </main>
      <footer className="footer">
        <span>OpenYourDesign</span>
        <a href="https://github.com/JJongyn/OpenYourDesign">GitHub</a>
      </footer>
    </>
  );
}

function designPreview(story: Story) {
  return `---
name: ${story.title}
colors:
  primary: "${story.palette[0]}"
---

# ${story.title}

${story.summary}

${story.prompt}`;
}
