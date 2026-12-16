import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";

type Share = { id: string; name: string; shared: boolean; preview: boolean };
type Preview = {
  status: string;
  detail: string;
  path: string;
  collision: boolean;
  other_servers: string[];
  block: string;
  installed: boolean;
  server_ready: boolean;
  server_path: string;
  repair: string;
  host_status: string;
  host_detail: string;
  claude: string;
  copilot: string;
  app_library?: string;
  codex_library?: string;
  host_library?: string;
  library_kind?: string;
  mismatch?: boolean;
  activity?: string;
  analysis_enabled?: boolean;
  style_enabled?: boolean;
};
type Rule = {
  id: string;
  category: string;
  description: string;
  value: string;
  evidence_source?: string;
  revision?: string | null;
};
type ContractAsset = {
  id: string;
  analysis?: {
    contract?: { rules?: Rule[] };
    fields?: Record<string, { source?: string; text?: string }>;
    conflicts?: unknown[];
    execution?: { mode?: string; model?: string; duration?: string; usage?: string };
  };
};

export function AgentPanel() {
  const [shares, setShares] = useState<Share[]>([]);
  const [preview, setPreview] = useState<Preview | null>(null);
  const [approved, setApproved] = useState(false);
  const [allowAnalysis, setAllowAnalysis] = useState(false);
  const [message, setMessage] = useState("");

  async function refresh() {
    setShares(await invoke<Share[]>("shares"));
    const next = await invoke<Preview>("agent_preview");
    setAllowAnalysis(Boolean(next.analysis_enabled));
    setPreview(next);
  }

  useEffect(() => {
    void refresh().catch((error) => setMessage(String(error)));
  }, []);

  return (
    <section className="agent-panel">
      <div className="agent-path-card">
      <h2>Libraries</h2>
      <div className="agent-library-paths">
      <p><small>This app</small><strong>{preview?.library_kind || "Checking…"}</strong><code>{preview?.app_library || "Checking…"}</code></p>
      <p><small>Codex library</small><code>{preview?.codex_library || "Not set"}</code></p>
      <p><small>Browser host</small><code>{preview?.host_library || "Not set"}</code></p>
      </div>
      {preview?.mismatch && (
        <p className="agent-warning">These paths differ. Review the change below before updating Codex. Collections stay unshared.</p>
      )}
      </div>
      <div className="agent-visibility-card">
      <h2>What an agent can see</h2>
      <p>Connected agent: Codex is {preview?.status || "still being checked"}.</p>
      <p>
        Library: {preview?.library_kind || "Checking…"}.
        {preview?.mismatch
          ? " The app, Codex, and browser paths do not match."
          : " The recorded paths are shown above."}
      </p>
      <p>
        Shared collections:{" "}
        {shares.filter((share) => share.shared).map((share) => share.name).join(", ") || "none"}
      </p>
      <p>Analysis drafts: {preview?.analysis_enabled ? "allowed" : "off"}.</p>
      <p>Disconnect removes only the OpenYourDesign entry after the approval box is checked.</p>
      <p>
        A collection stays private until its Share box is on. Copy Prompt, DESIGN.md, and a Design
        Pack work without a connection. An agent keeps anything it already read.
      </p>
      </div>
      <div className="agent-share-list">
      {shares.map((share) => (
        <div className="setting agent-share-card" key={share.id}>
          <div>
            <h3>{share.name}</h3>
            <p>{share.shared ? "Shared" : "Not shared"}</p>
          </div>
          <div className="row">
            <label className="check">
              <input
                type="checkbox"
                checked={share.shared}
                onChange={(event) =>
                  void invoke<Share[]>("set_share", {
                    id: share.id,
                    shared: event.target.checked,
                    preview: share.preview,
                  }).then(setShares)
                }
              />
              Share
            </label>
            <label className="check">
              <input
                type="checkbox"
                checked={share.preview}
                disabled={!share.shared}
                onChange={(event) =>
                  void invoke<Share[]>("set_share", {
                    id: share.id,
                    shared: true,
                    preview: event.target.checked,
                  }).then(setShares)
                }
              />
              Preview
            </label>
          </div>
        </div>
      ))}
      {!shares.length && <p>Create a collection before sharing it.</p>}
      </div>
      <div className="setting block agent-codex-card">
        <h3>Codex</h3>
        <p>{preview?.status || "Checking…"}</p>
        <p>{preview?.detail}</p>
        {preview?.activity && <p>{preview.activity}</p>}
        {preview && (
          <details>
            <summary>Advanced connection details</summary>
            <p>File: {preview.path}</p>
            <p>
              Other servers kept:{" "}
              {preview.other_servers.length ? preview.other_servers.join(", ") : "none found"}
              {preview.collision ? ". An OpenYourDesign entry is already present." : ""}
            </p>
            {preview.block && <pre>{preview.block}</pre>}
            {preview.repair && <p>{preview.repair}</p>}
          </details>
        )}
        <label className="check">
          <input
            type="checkbox"
            checked={approved}
            onChange={(event) => setApproved(event.target.checked)}
          />
          I approve this change to the Codex config. A backup is written beside the file.
        </label>
        <label className="check">
          <input
            type="checkbox"
            checked={allowAnalysis}
            onChange={(event) => setAllowAnalysis(event.target.checked)}
          />
          Allow analysis drafts. This stays off until you approve registration. It does not share every collection.
        </label>
        <div className="row">
          <button
            className="secondary"
            type="button"
            disabled={!approved || !preview?.server_ready}
            onClick={() =>
              void invoke("agent_install", { approved: true, allowAnalysis })
                .then(() => refresh())
                .then(() => setMessage("Codex registration updated"))
                .catch((error) => setMessage(String(error)))
            }
          >
            {preview?.repair ? "Update Codex path" : "Register Codex"}
          </button>
          <button
            className="secondary"
            type="button"
            disabled={!approved}
            onClick={() =>
              void invoke("agent_remove", { approved: true })
                .then(() => refresh())
                .then(() => setMessage("Codex registration removed"))
                .catch((error) => setMessage(String(error)))
            }
          >
            Disconnect
          </button>
        </div>
      </div>
      <div className="agent-secondary-grid">
      <div className="setting block">
        <h3>Claude Code</h3>
        <p>{preview?.claude || "Checking…"}</p>
        <p>
          This app does not write Claude’s config and has not verified a Claude session. Copy Prompt
          or DESIGN.md works without a connection.
        </p>
      </div>
      <div className="setting block">
        <h3>GitHub Copilot</h3>
        <p>{preview?.copilot || "Checking…"}</p>
        <p>
          This app does not write Copilot’s config and has not verified a Copilot session. Copy
          Prompt or DESIGN.md works without a connection.
        </p>
      </div>
      <div className="setting block">
        <h3>Browser capture</h3>
        <p>{preview?.host_status || "Checking…"}</p>
        <p>{preview?.host_detail}</p>
        <p>The extension saves the visible tab only after its button is pressed.</p>
      </div>
      <div className="setting block">
        <h3>Generic MCP client</h3>
        <p>Not configured</p>
        <p>
          {preview?.server_path
            ? `Server: ${preview.server_path}`
            : "The bundled oyd-mcp was not found in this app."}
        </p>
      </div>
      </div>
      {message && <p>{message}</p>}
    </section>
  );
}

export function ContractEditor({
  asset,
  onSaved,
}: {
  asset: ContractAsset;
  onSaved: (asset: ContractAsset) => void;
}) {
  const initial = asset.analysis?.contract?.rules || [];
  const [rules, setRules] = useState<Rule[]>(initial);
  const [draft, setDraft] = useState("");

  useEffect(() => {
    setRules(asset.analysis?.contract?.rules || []);
  }, [asset.id, asset.analysis]);

  function save(next: Rule[]) {
    setRules(next);
    void invoke<ContractAsset>("save_contract", { id: asset.id, rules: next }).then(onSaved);
  }

  return (
    <section>
      <h3>Design contract</h3>
      <p>Observed values stay evidence until you lock them.</p>
      {rules.map((rule) => (
        <div className="setting" key={rule.id}>
          <div>
            <strong>{rule.category}</strong>
            <input
              aria-label={`Edit ${rule.id}`}
              value={rule.description}
              onChange={(event) =>
                setRules(
                  rules.map((item) =>
                    item.id === rule.id
                      ? { ...item, description: event.target.value }
                      : item,
                  ),
                )
              }
              onBlur={(event) =>
                save(
                  rules.map((item) =>
                    item.id === rule.id
                      ? { ...item, description: event.target.value }
                      : item,
                  ),
                )
              }
            />
            <p>
              Evidence {rule.evidence_source || "USER_DEFINED"}
              {rule.revision ? ` · revision ${rule.revision}` : ""}
            </p>
          </div>
          <div className="row">
            <button
              className="secondary compact"
              type="button"
              onClick={() =>
                save(
                  rules.map((item) =>
                    item.id === rule.id
                      ? {
                          ...item,
                          category: item.category === "locked" ? "flexible" : "locked",
                        }
                      : item,
                  ),
                )
              }
            >
              {rule.category === "locked" ? "Unlock" : "Lock"}
            </button>
            <button
              className="secondary compact"
              type="button"
              onClick={() => save(rules.filter((item) => item.id !== rule.id))}
            >
              Remove
            </button>
          </div>
        </div>
      ))}
      <div className="row">
        <input
          aria-label="New rule"
          value={draft}
          onChange={(event) => setDraft(event.target.value)}
          placeholder="Do not invent decorative illustrations"
        />
        <button
          className="secondary compact"
          type="button"
          onClick={() => {
            const description = draft.trim();
            if (!description) return;
            const rule = {
              id: `rule-${crypto.randomUUID().slice(0, 8)}`,
              category: "negative",
              description,
              value: "",
            };
            setDraft("");
            save([...rules, rule]);
          }}
        >
          Add negative rule
        </button>
      </div>
    </section>
  );
}

export type AnalysisTask = {
  id: string;
  reference_id: string;
  status: string;
  authorized: boolean;
  source_revision: string;
  checksum: string;
  expires: string;
  detail: string;
  model: string;
  usage: string;
  reused?: boolean;
};

type Review = {
  task: AnalysisTask;
  observed: { palette?: string[]; width?: number | null; height?: number | null };
  inferred: Record<string, { source?: string; text?: string }>;
  existing_rules: { rules?: Rule[] };
  proposals: Array<{ id?: string; category?: string; description?: string; value?: string }>;
  conflicts: Array<{ proposal_id?: string; locked_id?: string; reason?: string }>;
  model: string;
  usage: string;
};

export function analysisLabel(
  task?: { status: string; authorized: boolean },
  analyzed?: boolean,
) {
  if (!task) return analyzed ? "Analyzed" : "Not analyzed";
  if (task.status === "review_required" || task.status === "draft_submitted") return "Draft available";
  if (task.status === "accepted") return "Analyzed";
  if (task.status === "failed" || task.status === "expired") return "Failed";
  if (task.status === "claimed" || (task.status === "pending" && task.authorized)) return "Analysis pending";
  if (task.status === "pending") return "Ready for analysis";
  return analyzed ? "Analyzed" : "Not analyzed";
}

export function AnalysisReview({
  taskId,
  onChanged,
}: {
  taskId: string;
  onChanged: () => void;
}) {
  const [review, setReview] = useState<Review | null>(null);
  const [picked, setPicked] = useState<string[]>([]);
  const [note, setNote] = useState("");
  useEffect(() => {
    void invoke<Review>("analysis_review", { id: taskId })
      .then(setReview)
      .catch((error) => setNote(String(error)));
  }, [taskId]);
  if (!review) return <p>{note || "Loading draft…"}</p>;
  const conflictIds = new Set(review.conflicts.map((item) => item.proposal_id));
  return (
    <section>
      <h3>Draft review</h3>
      <p>Observed palette stays measured. The model text below is an interpretation.</p>
      <p>
        {review.observed.palette?.join(" ") || "No measured palette"} · {review.model || "UNKNOWN"} ·{" "}
        {review.usage || "UNKNOWN"}
      </p>
      <h3>Existing contract</h3>
      {(review.existing_rules.rules || []).map((rule) => (
        <p key={rule.id}>
          {rule.category}: {rule.description}
        </p>
      ))}
      <h3>Model interpretation</h3>
      {Object.entries(review.inferred).map(([key, field]) => (
        <p key={key}>
          {key} ({field.source || "UNKNOWN"}): {field.text || ""}
        </p>
      ))}
      <h3>Proposed rules</h3>
      {review.proposals.map((proposal) => (
        <label className="check" key={proposal.id}>
          <input
            type="checkbox"
            disabled={conflictIds.has(proposal.id)}
            checked={picked.includes(proposal.id || "")}
            onChange={(event) =>
              setPicked((items) =>
                event.target.checked
                  ? [...items, proposal.id || ""]
                  : items.filter((item) => item !== proposal.id),
              )
            }
          />
          {proposal.category}: {proposal.description}
          {conflictIds.has(proposal.id) ? " Locked rule stays." : ""}
        </label>
      ))}
      {review.conflicts.map((conflict) => (
        <p key={`${conflict.locked_id}-${conflict.proposal_id}`}>{conflict.reason}</p>
      ))}
      <p>Accept writes a new revision. Locked rules are not rewritten from this draft.</p>
      <div className="row">
        <button
          className="primary compact"
          type="button"
          onClick={() =>
            void invoke("accept_analysis", { id: taskId, selected: picked })
              .then(() => {
                setNote("Draft accepted");
                onChanged();
              })
              .catch((error) => setNote(String(error)))
          }
        >
          Accept result
        </button>
        <button
          className="secondary compact"
          type="button"
          onClick={() =>
            void invoke("reject_analysis", { id: taskId })
              .then(() => {
                setNote("Draft rejected");
                onChanged();
              })
              .catch((error) => setNote(String(error)))
          }
        >
          Reject result
        </button>
      </div>
      {note && <p>{note}</p>}
    </section>
  );
}
