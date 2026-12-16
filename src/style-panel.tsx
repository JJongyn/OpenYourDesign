import { useEffect, useState } from "react";
import type { FormEvent } from "react";
import { invoke } from "@tauri-apps/api/core";

type StyleItem = {
  statement: string;
  polarity: string;
  evidence: string;
  count: number;
  references: string[];
};

type Profile = {
  domain: string;
  scope: string;
  sharing: string;
  preferred: StyleItem[];
  negative: StyleItem[];
  interest: StyleItem[];
  insufficient: string[];
  references: string[];
};

type Recorded = {
  id: string;
  domain: string;
  scope: string;
  polarity: string;
  statement: string;
  evidence: string;
  share: boolean;
};

const DOMAINS = ["global", "web", "photography", "illustration", "branding", "editorial", "presentation"];
const SCOPES = ["global", "domain", "collection", "project"];

function group(items: StyleItem[], words: string[]) {
  return items.filter((item) => words.some((word) => item.statement.toLowerCase().includes(word)));
}

export function StylePanel() {
  const [domain, setDomain] = useState("global");
  const [scope, setScope] = useState("global");
  const [profile, setProfile] = useState<Profile | null>(null);
  const [records, setRecords] = useState<Recorded[]>([]);
  const [statement, setStatement] = useState("");
  const [polarity, setPolarity] = useState("prefer");
  const [share, setShare] = useState(false);
  const [editing, setEditing] = useState("");
  const [note, setNote] = useState("");

  function load(nextDomain = domain, nextScope = scope) {
    void invoke<Profile>("style_profile", { domain: nextDomain, scope: nextScope })
      .then(setProfile)
      .catch((error) => setNote(String(error)));
    void invoke<Recorded[]>("list_preferences", { domain: nextDomain, scope: nextScope })
      .then(setRecords)
      .catch((error) => setNote(String(error)));
  }

  useEffect(() => {
    load();
  }, [domain, scope]);

  const preferred = profile?.preferred ?? [];
  const negative = profile?.negative ?? [];
  const colors = group(preferred, ["color", "palette", "muted", "dark", "paper"]);
  const type = group(preferred, ["type", "typograph"]);
  const layout = group(preferred, ["layout", "whitespace", "space", "density"]);
  const imagery = group(preferred, ["photo", "image"]);
  const direction = preferred.filter(
    (item) => !colors.includes(item) && !type.includes(item) && !layout.includes(item) && !imagery.includes(item),
  );
  const empty = preferred.length + negative.length + (profile?.interest.length ?? 0) === 0;

  function save(event: FormEvent) {
    event.preventDefault();
    const call = editing
      ? invoke("update_preference", { id: editing, domain, scope, polarity, statement, share })
      : invoke("add_preference", { domain, scope, polarity, statement, share });
    void call
      .then(() => {
        setStatement("");
        setEditing("");
        setNote(editing ? "Preference updated" : "Preference saved");
        load();
      })
      .catch((error) => setNote(String(error)));
  }

  return (
    <section className="settings">
      <h1>My style</h1>
      <p>
        This file is reusable taste. DESIGN.md is the specification for one reference.
        A saved reference is interest. A locked rule stays in its collection.
        What you write outranks both. Counts are stored choices, not a score.
      </p>
      <div className="row">
        <label>
          Domain
          <select aria-label="Style domain" value={domain} onChange={(event) => setDomain(event.target.value)}>
            {DOMAINS.map((item) => (
              <option key={item} value={item}>{item}</option>
            ))}
          </select>
        </label>
        <label>
          Scope
          <select aria-label="Style scope" value={scope} onChange={(event) => setScope(event.target.value)}>
            {SCOPES.map((item) => (
              <option key={item} value={item}>{item}</option>
            ))}
          </select>
        </label>
      </div>
      <p>Export applies to {domain} / {scope}. Other domains stay in their own files.</p>
      {empty ? (
        <p>No taste is recorded for this view. Add a preference, or leave feedback on a reference.</p>
      ) : (
        <>
          <h2>Direction</h2>
          {direction.length ? direction.map((item) => <PreferenceLine key={item.statement} item={item} />) : <p>None recorded.</p>}
          <h2>Color</h2>
          {colors.length ? colors.map((item) => <PreferenceLine key={item.statement} item={item} />) : <p>None recorded.</p>}
          <h2>Typography</h2>
          {type.length ? type.map((item) => <PreferenceLine key={item.statement} item={item} />) : <p>None recorded.</p>}
          <h2>Layout</h2>
          {layout.length ? layout.map((item) => <PreferenceLine key={item.statement} item={item} />) : <p>None recorded.</p>}
          <h2>Image style</h2>
          {imagery.length ? imagery.map((item) => <PreferenceLine key={item.statement} item={item} />) : <p>None recorded.</p>}
          <h2>Avoid</h2>
          {negative.length ? negative.map((item) => <PreferenceLine key={item.statement} item={item} />) : <p>None recorded.</p>}
          <h2>References</h2>
          {profile?.references.length ? <p>{profile.references.join(", ")}</p> : <p>No supporting reference is attached.</p>}
        </>
      )}
      {profile?.insufficient.map((item) => <p key={item}>{item}</p>)}
      <form className="stack" onSubmit={save}>
        <input
          aria-label="Preference"
          value={statement}
          maxLength={240}
          placeholder="Generous whitespace"
          onChange={(event) => setStatement(event.target.value)}
        />
        <select aria-label="Preference kind" value={polarity} onChange={(event) => setPolarity(event.target.value)}>
          <option value="prefer">Prefer</option>
          <option value="required">Required</option>
          <option value="flexible">Flexible</option>
          <option value="avoid">Avoid</option>
        </select>
        <label className="check">
          <input type="checkbox" checked={share} onChange={(event) => setShare(event.target.checked)} />
          Allow this preference in the shared profile
        </label>
        <button className="primary" type="submit">{editing ? "Save preference" : "Add preference"}</button>
      </form>
      <h2>Recorded preferences</h2>
      {records.length === 0 && <p>No stored preference in this view.</p>}
      {records.map((record) => (
        <div className="row" key={record.id}>
          <p>
            {record.statement} · {record.evidence === "explicit" ? "you wrote this" : record.evidence} · {record.domain}/{record.scope}
          </p>
          <button
            className="secondary compact"
            type="button"
            onClick={() => {
              setEditing(record.id);
              setStatement(record.statement);
              setPolarity(record.polarity);
              setShare(record.share);
            }}
          >
            Edit
          </button>
          <button
            className="secondary compact"
            type="button"
            onClick={() =>
              void invoke("remove_preference", { id: record.id })
                .then(() => {
                  setNote("Preference removed");
                  load();
                })
                .catch((error) => setNote(String(error)))
            }
          >
            Remove
          </button>
        </div>
      ))}
      <div className="row">
        <button
          className="secondary"
          type="button"
          onClick={() =>
            void invoke("set_style_shared", { enabled: profile?.sharing !== "on" }).then(() => load())
          }
        >
          {profile?.sharing === "on" ? "Stop sharing personal style" : "Share personal style with agents"}
        </button>
        <button
          className="primary"
          type="button"
          onClick={() =>
            void invoke<boolean>("export", { id: "", format: "my-style", domain, scope })
              .then((saved) => {
                if (saved) setNote(`MY_STYLE.md exported for ${domain} / ${scope}`);
              })
              .catch((error) => setNote(String(error)))
          }
        >
          Export MY_STYLE.md
        </button>
      </div>
      {note && <p>{note}</p>}
    </section>
  );
}

function PreferenceLine({ item }: { item: StyleItem }) {
  const source = item.evidence === "explicit" ? "you wrote this" : item.evidence;
  return (
    <p>
      {item.statement} · {source} · {item.count}
    </p>
  );
}
