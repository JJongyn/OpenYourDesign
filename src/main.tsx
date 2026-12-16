import { useCallback, useEffect, useRef, useState } from "react";
import type { FormEvent, ReactNode } from "react";
import { createRoot } from "react-dom/client";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import {
  Archive,
  ArrowLeft,
  ArrowDownToLine,
  CheckCircle2,
  Check,
  Globe2,
  Image,
  LayoutGrid,
  List,
  Plus,
  Search,
  ShieldCheck,
  Settings2,
  Sparkles,
  Star,
  Trash2,
  Upload,
  X,
} from "lucide-react";
import "./style.css";
import { AgentPanel, AnalysisReview, ContractEditor, analysisLabel } from "./workspace";
import type { AnalysisTask } from "./workspace";
import { StylePanel } from "./style-panel";
import codexLogo from "./assets/codex.svg";
import claudeCodeLogo from "./assets/claudecode.svg";
import copilotLogo from "./assets/github-copilot.svg";
import copilotDarkLogo from "./assets/github-copilot-dark.svg";
import openaiLogo from "./assets/openai.svg";
import openaiLightLogo from "./assets/openai-light.svg";
import claudeLogo from "./assets/claude.svg";

type Asset = {
  id: string;
  title: string;
  kind: "web" | "image";
  source: string;
  width: number | null;
  height: number | null;
  palette: string[];
  tags: string;
  note: string;
  favorite: boolean;
  deleted: boolean;
  collection: string | null;
  revision: string | null;
  summary: string | null;
  prompt: string | null;
  origin: string | null;
  evidence: Record<string, unknown>;
  created: string;
  design_type?: string;
  provider?: string | null;
  model?: string | null;
  schema_version?: string | null;
  analysis?: {
    fields?: Record<string, { source?: string; text?: string }>;
    conflicts?: unknown[];
    execution?: { mode?: string; model?: string; duration?: string; usage?: string };
    contract?: {
      rules?: Array<{
        id: string;
        category: string;
        description: string;
        value: string;
        evidence_source?: string;
        revision?: string | null;
      }>;
    };
    negative?: string[];
  };
  prompts?: Record<string, string>;
};
type Collection = { id: string; name: string };
type KitChoice = { asset_id: string; title: string; rule: string };
type Kit = {
  id: string;
  name: string;
  members: Array<{ asset_id: string; roles: Array<{ role: string; priority: number }> }>;
  output: {
    prompt?: string;
    design_md?: string;
    roles?: Record<string, KitChoice & { source?: string; override?: boolean }>;
    conflicts?: Array<{ role: string; reason: string; choices: KitChoice[] }>;
    overrides?: Record<string, string>;
  };
  updated: string;
};
type View = "library" | "connections" | "settings" | "kits" | "agents" | "style";
const ORIGIN_LABELS: Record<string, string> = {
  fixture: "Sample",
  manual: "Manual",
  deterministic: "Measured",
  codex: "Codex",
  claude: "Claude",
  openai: "OpenAI",
  anthropic: "Anthropic",
  copilot: "Copilot",
  composed: "Composed",
};
const FEEDBACK = [
  ["like", "Like this"],
  ["layout", "Prefer layout"],
  ["colors", "Prefer colors"],
  ["too-dense", "Too dense"],
  ["too-generic", "Too generic"],
] as const;
async function readEncoded(file: File) {
  if (file.size > 30 * 1024 * 1024) throw new Error("Image exceeds the 30 MiB limit");
  const dataUrl = await new Promise<string>((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => resolve(String(reader.result));
    reader.onerror = () => reject(new Error("Unable to read image"));
    reader.readAsDataURL(file);
  });
  return dataUrl.split(",")[1];
}
type Revision = {
  id: string;
  parent: string | null;
  origin: string;
  summary: string;
  prompt: string;
  created: string;
  provider?: string | null;
  model?: string | null;
};
type ImportResult = { Ok: Asset } | { Err: string };
type Provider = {
  id: string;
  installed: boolean;
  auth: string;
  live: string;
  label?: string;
  detail?: string;
  version?: string | null;
  image_input?: string;
  structured_output?: string;
  isolation?: string;
};
type ProviderModel = {
  provider: string;
  providerName: string;
  id: string;
  name: string;
  description: string;
  isDefault: boolean;
};
type Modal =
  | "capture"
  | "collection"
  | "rename-collection"
  | "edit"
  | "prompt"
  | "trash"
  | "analysis"
  | null;

function analysisMark(asset: Asset, task?: AnalysisTask) {
  if (task && !["cancelled", "rejected"].includes(task.status)) return analysisLabel(task, Boolean(asset.revision));
  if (asset.origin && ["claude", "openai", "anthropic"].includes(asset.origin)) return "AI analyzed";
  if (asset.origin === "codex") return asset.provider ? "AI analyzed" : "Imported";
  if (asset.origin === "deterministic") return "Measured";
  if (asset.origin === "manual" && asset.prompt) return "Guidance saved";
  if (!asset.prompt && !asset.summary && asset.origin !== "fixture") return "Not analyzed";
  return "";
}

type Tab = "Overview" | "Prompt" | "Tokens" | "Evidence" | "History";
const rooms = [
  ["all", "Gallery", LayoutGrid],
  ["favorites", "Favorites", Star],
] as const;
const tabs: Tab[] = ["Overview", "Prompt", "Tokens", "Evidence", "History"];

function Preview({ asset, large = false }: { asset: Asset; large?: boolean }) {
  const [url, setUrl] = useState<string | null>(null);
  const ref = useRef<HTMLDivElement>(null);
  useEffect(() => {
    if (!asset.width) return;
    let active = true;
    const observer = new IntersectionObserver(
      (entries) => {
        if (!entries.some((entry) => entry.isIntersecting)) return;
        observer.disconnect();
        invoke<string | null>("thumb", { id: asset.id })
          .then((value) => {
            if (active) setUrl(value);
          })
          .catch(() => {});
      },
      { rootMargin: "180px" },
    );
    if (ref.current) observer.observe(ref.current);
    return () => {
      active = false;
      observer.disconnect();
    };
  }, [asset.id, asset.width]);
  return (
    <div
      ref={ref}
      className={`preview ${large ? "large" : ""}`}
      style={{ background: asset.palette[0] || undefined }}
    >
      {url ? (
        <img
          className={asset.kind === "web" ? "web-preview" : undefined}
          src={url}
          alt={asset.title}
        />
      ) : asset.kind === "web" ? (
        <Globe2 size={29} />
      ) : (
        <Image size={29} />
      )}
    </div>
  );
}

function Dialog({
  title,
  subtitle,
  onClose,
  children,
}: {
  title: string;
  subtitle?: string;
  onClose: () => void;
  children: ReactNode;
}) {
  const ref = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    ref.current?.showModal();
  }, []);
  return (
    <dialog
      ref={ref}
      onCancel={(event) => {
        event.preventDefault();
        onClose();
      }}
      onClick={(e) => {
        if (e.target === e.currentTarget) onClose();
      }}
      aria-labelledby="dialog-title"
    >
      <section>
        <header className="dialog-heading">
          <div>
            <h2 id="dialog-title">{title}</h2>
            {subtitle && <p>{subtitle}</p>}
          </div>
          <button className="icon" aria-label="Close dialog" onClick={onClose}>
            <X size={18} />
          </button>
        </header>
        {children}
      </section>
    </dialog>
  );
}

function App() {
  const [assets, setAssets] = useState<Asset[]>([]),
    [collections, setCollections] = useState<Collection[]>([]);
  const [scope, setScope] = useState("all"),
    [query, setQuery] = useState(""),
    [selected, select] = useState("");
  const [sort, setSort] = useState(localStorage.getItem("oyd-sort") || "recent"),
    [tab, setTab] = useState<Tab>("Overview"),
    [modal, setModal] = useState<Modal>(null);
  const [view, setView] = useState<View>("library");
  const [kits, setKits] = useState<Kit[]>([]);
  const [largePreview, setLargePreview] = useState(false);
  const [theme, setTheme] = useState(
    localStorage.getItem("oyd-theme") || "system",
  );
  const [working, setWorking] = useState(false),
    [error, setError] = useState(""),
    [toast, setToast] = useState("");
  const [pasted, setPasted] = useState("");
  const [history, setHistory] = useState<Revision[]>([]),
    [storage, setStorage] = useState("");
  const [ready, setReady] = useState(false),
    [drag, setDrag] = useState(false);
  const [providers, setProviders] = useState<Provider[]>([]),
    [exportFormat, setExportFormat] = useState("design-md");
  const [layout, setLayout] = useState<"grid" | "list">(
      localStorage.getItem("oyd-layout") === "list" ? "list" : "grid",
    ),
    [paletteOpen, setPaletteOpen] = useState(false),
    [inspectorWidth, setInspectorWidth] = useState(0),
    [planText, setPlanText] = useState(""),
    [chosen, setChosen] = useState<string[]>([]),
    [tasks, setTasks] = useState<AnalysisTask[]>([]),
    [roles, setRoles] = useState<Record<string, string>>({}),
    [kitName, setKitName] = useState(""),
    [modelId, setModelId] = useState("");
  const search = useRef<HTMLInputElement>(null);
  const listGeneration = useRef(0);
  const current = assets.find((a) => a.id === selected);
  const [formatView, setFormatView] = useState("prompt");
  const [preview, setPreview] = useState<{asset: Asset; format: string; text: string}>();
  const format = tab === "Tokens" ? "tokens" : tab === "Prompt" ? formatView : "prompt";
  const previewReady = preview && preview.asset === current && preview.format === format;
  const sheet = previewReady ? preview.text : "";
  const [analysisProvider, setAnalysisProvider] = useState(localStorage.getItem("oyd-analysis-provider") || "codex");
  const [analysisModel, setAnalysisModel] = useState(localStorage.getItem("oyd-analysis-model") || "");
  const analysisSelection = useRef({ provider: analysisProvider, model: analysisModel });
  const [providerModels, setProviderModels] = useState<ProviderModel[]>([]);
  const [modelsLoading, setModelsLoading] = useState(true);
  const [modelsError, setModelsError] = useState("");
  const modelDiscovery = useRef<Promise<void> | null>(null);
  const [captureImage, setCaptureImage] = useState<File | null>(null);
  const [captureStage, setCaptureStage] = useState("");
  const captureDraft = useRef<{ file: File | null; url: string; asset: Asset } | null>(null);
  const taskFor = (id: string) => tasks.find((task) => task.reference_id === id);
  const currentTask = current ? taskFor(current.id) : undefined;
  useEffect(() => {
    document.querySelector<HTMLElement>(".settings")?.scrollTo(0, 0);
  }, [view]);
  const scopeTitle =
    rooms.find((f) => f[0] === scope)?.[1] ||
    (scope === "trash" ? "Trash" : "") ||
    collections.find((c) => c.id === scope)?.name ||
    "Library";
  const sorted = (sort === "oldest" ? [...assets].reverse() : [...assets]).sort((a, b) =>
      sort === "name"
        ? a.title.localeCompare(b.title)
        : sort === "favorite"
          ? Number(b.favorite) - Number(a.favorite)
          : 0
    );
  const currentCollection = collections.find((c) => c.id === scope);
  useEffect(() => {
    localStorage.setItem("oyd-sort", sort);
    localStorage.setItem("oyd-layout", layout);
  }, [sort, layout]);
  const refreshKits = useCallback(
    () => invoke<Kit[]>("design_kits").then(setKits),
    [],
  );
  useEffect(() => {
    if (view === "kits") void refreshKits().catch((e) => setError(String(e)));
  }, [view, refreshKits]);

  const refresh = useCallback(async () => {
    const generation = ++listGeneration.current;
    const next = await invoke<Asset[]>("list", { query, scope });
    const nextTasks = await invoke<AnalysisTask[]>("analysis_tasks").catch(() => []);
    if (generation === listGeneration.current) {
      setAssets(next);
      setTasks(nextTasks);
      setReady(true);
    }
  }, [scope, query]);
  const refreshCollections = () =>
    invoke<Collection[]>("collections").then(setCollections);
  const discoverModels = useCallback(async () => {
    if (modelDiscovery.current) return modelDiscovery.current;
    setModelsLoading(true);
    setModelsError("");
    const request = (async () => {
      try {
        const models = await invoke<ProviderModel[]>("provider_models");
        setProviderModels(models);
        if (!models.some((item) => item.id === analysisSelection.current.model && item.provider === analysisSelection.current.provider)) {
          const preferred = models.find((item) => item.isDefault) || models[0];
          analysisSelection.current = { provider: preferred?.provider || "", model: preferred?.id || "" };
          setAnalysisProvider(preferred?.provider || "");
          setAnalysisModel(preferred?.id || "");
          localStorage.setItem("oyd-analysis-provider", preferred?.provider || "");
          localStorage.setItem("oyd-analysis-model", preferred?.id || "");
        }
      } catch (error) {
        setModelsError(String(error));
      } finally {
        setModelsLoading(false);
      }
    })();
    modelDiscovery.current = request;
    try {
      await request;
    } finally {
      if (modelDiscovery.current === request) modelDiscovery.current = null;
    }
  }, []);
  useEffect(() => {
    if (!current) {
      setPreview(undefined);
      return;
    }
    const id = current.id;
    let active = true;
    void invoke<string>("render_text", { id, format })
      .then((text) => {
        if (active) setPreview({asset: current, format, text});
      })
      .catch(() => {
        if (active) setPreview({asset: current, format, text: ""});
      });
    return () => {
      active = false;
    };
  }, [current, format]);
  useEffect(() => {
    const task = setTimeout(
      () => refresh().catch((e) => setError(String(e))),
      query ? 120 : 0,
    );
    return () => {
      clearTimeout(task);
      listGeneration.current++;
    };
  }, [query, refresh]);
  useEffect(() => {
    refreshCollections().catch((e) => setError(String(e)));
    invoke<string>("library_path")
      .then(setStorage)
      .catch(() => {});
  }, []);
  useEffect(() => {
    let active = true;
    invoke<Provider[]>("providers")
      .then(async (items) => {
        if (!active) return;
        setProviders(items);
        await discoverModels();
      })
      .catch((e) => { if (active) setError(String(e)); });
    return () => { active = false; };
  }, [discoverModels]);
  useEffect(() => {
    if (view !== "connections") return;
    let active = true;
    invoke<Provider[]>("providers")
      .then(async (items) => {
        if (active) setProviders(items);
        await discoverModels();
      })
      .catch(() => {});
    return () => { active = false; };
  }, [view, discoverModels]);
  useEffect(() => {
    let active = true;
    const listeners = [
      listen<boolean>("oyd-drag", (event) => {
        if (active) setDrag(event.payload);
      }),
      listen<{ Ok: ImportResult[] } | { Err: string }>(
        "oyd-import",
        (event) => {
          if (!active) return;
          const payload = event.payload;
          if ("Err" in payload) {
            setError(payload.Err);
            return;
          }
          const good = payload.Ok.find((result) => "Ok" in result);
          if (good && "Ok" in good) {
            afterImport(good.Ok);
            void refresh().catch((e) => setError(String(e)));
          }
          const failure = payload.Ok.find((result) => "Err" in result);
          if (failure && "Err" in failure) setError(failure.Err);
        },
      ),
    ];
    return () => {
      active = false;
      for (const pending of listeners)
        void pending.then((stop) => stop()).catch(() => {});
    };
  }, [refresh]);
  useEffect(() => {
    document.documentElement.dataset.theme = theme;
    localStorage.setItem("oyd-theme", theme);
  }, [theme]);
  useEffect(() => {
    if (!toast) return;
    const id = setTimeout(() => setToast(""), 3200);
    return () => clearTimeout(id);
  }, [toast]);
  useEffect(() => {
    if (tab !== "History" || !current || current.deleted) return;
    let active = true;
    invoke<Revision[]>("history", { id: current.id })
      .then((rows) => {
        if (active) setHistory(rows);
      })
      .catch((e) => {
        if (active) setError(String(e));
      });
    return () => {
      active = false;
    };
  }, [tab, current?.id, current?.revision, current?.deleted]);

  function navigate(next: string) {
    setView("library");
    setScope(next);
    setQuery("");
    select("");
    setChosen([]);
    setTab("Overview");
    setError("");
  }
  function showCapture(_mode: "image" | "web" = "image", url = "") {
    if (working) return;
    setPasted(url);
    setCaptureImage(null);
    captureDraft.current = null;
    setCaptureStage("");
    setError("");
    setModal("capture");
  }
  function chooseModel(model: ProviderModel) {
    analysisSelection.current = { provider: model.provider, model: model.id };
    setAnalysisProvider(model.provider);
    setAnalysisModel(model.id);
    localStorage.setItem("oyd-analysis-provider", model.provider);
    localStorage.setItem("oyd-analysis-model", model.id);
  }
  function sendCapture(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const form = new FormData(event.currentTarget);
    const url = String(form.get("url") || "").trim();
    let hostname = "";
    if (url) {
      try {
        const parsed = new URL(url);
        if (parsed.protocol !== "https:") throw new Error();
        hostname = parsed.hostname.replace(/^www\./, "");
      } catch {
        setError("Enter an HTTPS URL");
        return;
      }
    }
    const file = captureImage;
    if (!file && !url) {
      setError("Enter a website address or choose an image.");
      return;
    }
    const submitter = (event.nativeEvent as SubmitEvent).submitter as HTMLButtonElement | null;
    if (submitter?.value === "save") {
      void run(async () => {
        try {
          let asset: Asset;
          let notice = "";
          if (file) {
            setCaptureStage("Reading image and measuring colors…");
            asset = await invoke<Asset>("import_encoded", {
              title: hostname || file.name.replace(/\.[^.]+$/, "") || "Pasted image",
              encoded: await readEncoded(file),
              sourceUrl: url || null,
            });
          } else {
            setCaptureStage("Opening the page and taking a full-page screenshot…");
            try {
              asset = await invoke<Asset>("capture_page", { url });
            } catch (failure) {
              asset = await invoke<Asset>("save_link", { title: hostname, url });
              notice = `Saved as a link. The page could not be captured: ${String(failure)}`;
            }
          }
          if (asset.width) {
            setCaptureStage("Writing measured guidance…");
            asset = await invoke<Asset>("measure", { id: asset.id }).catch(() => asset);
          }
          afterImport(asset);
          setToast(notice || (asset.prompt ? "Reference saved with measured guidance" : "Reference saved"));
          await refresh();
        } finally {
          setCaptureStage("");
        }
      });
      return;
    }
    const model = providerModels.find((entry) => entry.provider === analysisProvider && entry.id === analysisModel);
    if (!model || modelsLoading) {
      setError("Choose a connected analysis model, or use Save without AI.");
      return;
    }
    if (!file && url && model.provider === "claude-code") {
      setError("Live website browsing currently works with Codex. Choose a Codex model, or attach a screenshot to analyze with Claude Code.");
      return;
    }
    void run(async () => {
      setCaptureStage("Checking analysis settings…");
      try {
        const plan = await invoke<{blocked: boolean; reason: string; transmits: string[]}>("provider_plan", { provider: model.provider, model: model.id });
        if (plan.blocked) throw new Error(plan.reason);
        if (!window.confirm(`Analyze with ${model.providerName} · ${model.name}? This sends ${plan.transmits.join(", ")}.`)) return;
        let draft = captureDraft.current;
        if (!draft || draft.file !== file || draft.url !== url) {
          if (!file) {
            setCaptureStage("Opening the page, clearing a dismissible popup, and inspecting its sections…");
            const asset = await invoke<Asset>("capture_page", { url });
            draft = { file, url, asset };
          } else {
            setCaptureStage("Reading image and measuring colors…");
            const encoded = await readEncoded(file);
            const asset = await invoke<Asset>("import_encoded", {
              title: hostname || file.name.replace(/\.[^.]+$/, "") || "Pasted image",
              encoded, sourceUrl: url || null,
            });
            draft = { file, url, asset };
          }
          captureDraft.current = draft;
        }
        setCaptureStage(
          !file && model.provider === "codex"
            ? `Agent is browsing the live page with ${model.name}…`
            : `Analyzing with ${model.providerName} · ${model.name}…`,
        );
        const asset = await invoke<Asset>("analyze_live", { id: draft.asset.id, provider: model.provider, model: model.id, approved: true });
        setCaptureStage("Opening the saved analysis…");
        afterImport(asset);
        setToast("Design analysis saved");
        await refresh();
      } catch (failure) {
        if (captureDraft.current?.file === file && captureDraft.current.url === url) {
          void refresh().catch(() => {});
          throw new Error(`${String(failure)} The reference is saved. You can retry Analyze.`);
        }
        throw failure;
      } finally {
        setCaptureStage("");
      }
    });
  }
  function openAsset(id: string) {
    select(id);
    setTab("Overview");
  }
  async function run(job: () => Promise<void>) {
    if (working) return;
    setWorking(true);
    setError("");
    try {
      await job();
    } catch (e) {
      setError(String(e));
    } finally {
      setWorking(false);
    }
  }
  function afterImport(asset: Asset) {
    setModal(null);
    setView("library");
    setQuery("");
    setScope("all");
    openAsset(asset.id);
    setToast("Reference saved");
  }
  function importFiles(files: File[]) {
    if (!files.length) return;
    void run(async () => {
      let first: Asset | undefined;
      const failures: string[] = [];
      for (const file of files) {
        try {
          const asset = await invoke<Asset>("import_encoded", {
            title: file.name.replace(/\.[^.]+$/, "") || "Pasted image",
            encoded: await readEncoded(file),
          });
          first ??= asset;
        } catch (e) {
          failures.push(String(e));
        }
      }
      if (first) {
        afterImport(first);
        await refresh();
      }
      if (failures.length) throw new Error(failures[0]);
    });
  }
  useEffect(() => {
    const key = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "n") {
        e.preventDefault();
        showCapture();
      }
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        setView("library");
        search.current?.focus();
        requestAnimationFrame(() => search.current?.focus());
      }
      if (
        (e.metaKey || e.ctrlKey) &&
        e.shiftKey &&
        e.key.toLowerCase() === "p" &&
        !(e.target as HTMLElement)?.closest("input,textarea,[contenteditable]")
      ) {
        e.preventDefault();
        setPaletteOpen((open) => !open);
      }
      if (e.key === "Escape" && paletteOpen) {
        setPaletteOpen(false);
        return;
      }
      if (e.key === "Escape" && !modal) select("");
      if (
        (e.key === "Backspace" || e.key === "Delete") &&
        (e.metaKey || e.key === "Delete") &&
        !modal &&
        view === "library" &&
        current &&
        !current.deleted &&
        !(e.target as HTMLElement)?.closest("input,textarea,select,[contenteditable]")
      ) {
        e.preventDefault();
        setModal("trash");
      }
    };
    const paste = (e: ClipboardEvent) => {
      if (
        (e.target as HTMLElement)?.closest("input,textarea,[contenteditable]")
      )
        return;
      const files = Array.from(e.clipboardData?.files || []);
      if (files.length) {
        e.preventDefault();
        if (modal === "capture" && !working) setCaptureImage(files[0]);
        else if (!working) importFiles(files);
        return;
      }
      const text = e.clipboardData?.getData("text/plain").trim() || "";
      if (/^https?:\/\//i.test(text)) {
        e.preventDefault();
        showCapture("image", text);
      }
    };
    window.addEventListener("keydown", key);
    window.addEventListener("paste", paste);
    return () => {
      window.removeEventListener("keydown", key);
      window.removeEventListener("paste", paste);
    };
  });
  function updateAsset(id: string, changes: Partial<Asset>, message: string) {
    void run(async () => {
      await invoke("update", { id, changes });
      setModal(null);
      await refresh();
      setToast(message);
    });
  }
  function updateMany(changes: Partial<Asset>, message: string) {
    const ids = chosen;
    void run(async () => {
      for (const id of ids) await invoke("update", { id, changes });
      setChosen([]);
      if (changes.deleted !== undefined && ids.includes(selected)) select("");
      await refresh();
      setToast(`${message} (${ids.length})`);
    });
  }
  function measureMany() {
    const ids = chosen.filter((id) => assets.find((a) => a.id === id)?.width);
    void run(async () => {
      if (!ids.length) throw new Error("Measure needs references with a stored screenshot.");
      for (const id of ids) await invoke("measure", { id });
      await refresh();
      setToast(`Measured guidance written for ${ids.length} reference${ids.length === 1 ? "" : "s"}`);
    });
  }
  function measureCurrent() {
    if (!current) return;
    const id = current.id;
    void run(async () => {
      const updated = await invoke<Asset>("measure", { id });
      setAssets((items) => items.map((item) => (item.id === updated.id ? updated : item)));
      setTab("Prompt");
      setToast("Measured guidance saved as a new revision");
    });
  }
  function purgeCurrent() {
    if (!current) return;
    if (!window.confirm(`Delete ${current.title} permanently? This cannot be undone.`)) return;
    const id = current.id;
    void run(async () => {
      await invoke("purge", { id });
      select("");
      await refresh();
      setToast("Reference deleted permanently");
    });
  }
  function emptyTrash() {
    if (!window.confirm(`Delete all ${assets.length} references in Trash permanently? This cannot be undone.`)) return;
    void run(async () => {
      const count = await invoke<number>("empty_trash");
      select("");
      await refresh();
      setToast(`Deleted ${count} reference${count === 1 ? "" : "s"} permanently`);
    });
  }
  function deleteCollection() {
    if (!currentCollection) return;
    if (!window.confirm(`Delete the collection “${currentCollection.name}”? Its references stay in your library.`)) return;
    const id = currentCollection.id;
    void run(async () => {
      await invoke("delete_collection", { id });
      await refreshCollections();
      navigate("all");
      setToast("Collection deleted. References kept.");
    });
  }
  function sendFeedback(kind: string) {
    if (!current) return;
    const id = current.id;
    void run(async () => {
      await invoke("record_feedback", { id, kind });
      setToast("Saved to My style");
    });
  }
  function importPack() {
    void run(async () => {
      const asset = await invoke<Asset | null>("import_pack");
      if (!asset) return;
      afterImport(asset);
      await refresh();
      setToast("Design Pack imported");
    });
  }
  function pickImages() {
    void run(async () => {
      const results = await invoke<Array<{ Ok: Asset } | { Err: string }>>("pick_images");
      const good = results.find((result) => "Ok" in result);
      if (good && "Ok" in good) {
        afterImport(good.Ok);
        await refresh();
      }
      const failure = results.find((result) => "Err" in result);
      if (failure && "Err" in failure) throw new Error(failure.Err);
    });
  }
  function demo() {
    void run(async () => {
      const count = await invoke<number>("demo");
      await refreshCollections();
      navigate("all");
      await refresh();
      setToast(
        count
          ? `Added ${count} sample references`
          : "Sample references already loaded",
      );
    });
  }
  function saveForm(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const form = new FormData(event.currentTarget);
    const field = (name: string) => String(form.get(name) || "");
    if (modal === "trash" && current) {
      updateAsset(current.id, { deleted: true }, "Moved to Trash");
      return;
    }
    if (modal === "edit" && current) {
      updateAsset(
        current.id,
        {
          title: field("title"),
          tags: field("tags"),
          note: field("note"),
          collection: field("collection"),
          ...(field("design_type")
            ? { design_type: field("design_type") }
            : {}),
          ...(field("source_url") ? { source_url: field("source_url") } : {}),
        },
        "Changes saved",
      );
      return;
    }
    void run(async () => {
      if (modal === "collection") {
        const collection = await invoke<Collection>("add_collection", {
          name: field("name"),
        });
        await refreshCollections();
        if (chosen.length) {
          for (const id of chosen) await invoke("update", { id, changes: { collection: collection.id } });
          setToast(`Collection created with ${chosen.length} reference${chosen.length === 1 ? "" : "s"}`);
        } else setToast("Collection created");
        navigate(collection.id);
      }
      if (modal === "rename-collection" && currentCollection) {
        await invoke("rename_collection", { id: currentCollection.id, name: field("name") });
        await refreshCollections();
        setToast("Collection renamed");
      }
      if (modal === "prompt" && current) {
        await invoke("revise", {
          id: current.id,
          summary: field("summary"),
          prompt: field("prompt"),
        });
        setTab("Prompt");
        setToast("Revision saved");
      }
      if (modal === "analysis" && current) {
        const asset = await invoke<Asset>("import_analysis", {
          id: current.id,
          document: field("document"),
          model: field("model"),
          duration: field("duration"),
          usage: field("usage"),
        });
        setAssets((items) => items.map((item) => (item.id === asset.id ? asset : item)));
        setTab("Prompt");
        setToast("Imported analysis saved");
      }
      setModal(null);
      await refresh();
    });
  }
  const reportError = error && (
    <div className="error" role="alert">
      <span>{error}</span>
      <button
        className="icon"
        onClick={() => setError("")}
        aria-label="Dismiss error"
      >
        <X size={15} />
      </button>
    </div>
  );
  const providerCard = (id: string, name: string) => {
    const statusId = id === "claude-code" || id === "claude-web" ? "claude" : id === "chatgpt" ? "codex" : id;
    const provider = providers.find((item) => item.id === statusId);
    const logo = id === "codex" ? codexLogo : id === "claude-code" ? claudeCodeLogo : id === "copilot" ? copilotLogo : id === "chatgpt" ? openaiLogo : id === "claude-web" ? claudeLogo : null;
    const connected = provider?.auth === "authenticated";
    const analysisAvailable = provider?.live === "available";
    return (
      <article className="provider-card" key={id}>
        <div className="provider-card-heading">
          <span className={`provider-logo-frame ${id === "codex" ? "codex" : id === "copilot" ? "copilot" : id === "chatgpt" ? "openai" : ""}`}>
            {logo ? (
              <>
                <img src={logo} alt="" />
                {id === "copilot" && <img className="copilot-dark-logo" src={copilotDarkLogo} alt="" />}
                {id === "chatgpt" && <img className="openai-light-logo" src={openaiLightLogo} alt="" />}
              </>
            ) : id === "openai" || id === "anthropic" ? (
              <Globe2 size={20} />
            ) : (
              <CheckCircle2 size={20} />
            )}
          </span>
          <div className="provider-name">
            <h3>{name}</h3>
            <p>{id === "chatgpt" || id === "claude-web" ? "Web account" : provider?.version || "Local app"}</p>
          </div>
          <span className={`provider-status ${connected ? analysisAvailable ? "available" : "blocked" : provider?.live || "checking"}`}>
            {connected ? analysisAvailable ? "Connected" : "Connected · analysis unavailable" : provider?.auth === "required" ? "Sign-in required" : provider?.label || "Checking…"}
          </span>
        </div>
        <p className="provider-description">
          {id === "chatgpt" ? "Uses your ChatGPT sign-in through Codex. Device-code sign-in is available." : id === "claude-web" ? "Uses your Claude sign-in through Claude Code's browser login." : provider?.detail || (id === "codex" ? "Use your existing Codex CLI installation." : id === "claude-code" ? "Use your existing Claude Code installation." : "Use your existing GitHub Copilot CLI installation.")}
        </p>
        <div className="provider-card-actions">
          <button
            type="button"
            className="secondary"
            onClick={() => {
              if (["codex", "chatgpt", "claude-code", "claude-web"].includes(id)) {
                const loginProvider = id === "codex" || id === "chatgpt" ? "codex" : "claude";
                void run(async () => {
                  await invoke("provider_login", { provider: loginProvider });
                  setToast(loginProvider === "codex"
                    ? "Terminal opened. Finish ChatGPT device-code sign-in there."
                    : "Terminal opened. Run /login to connect your Claude account.");
                });
              } else setToast(provider?.installed ? "Copilot CLI is installed" : provider?.label || "Checking local installation");
            }}
          >
            {connected ? "Reconnect account" : ["codex", "chatgpt", "claude-code", "claude-web"].includes(id) ? "Connect account" : provider?.installed ? "Installed" : "Check status"}
          </button>
        </div>
      </article>
    );
  };
  const swatches = (palette: string[], labeled = false) => (
    <div className={`swatches ${labeled ? "labeled" : ""}`}>
      {palette.map((color) => (
        <span key={color} title={color}>
          <i style={{ background: color }} />
          {labeled && <code>{color}</code>}
        </span>
      ))}
    </div>
  );
  return (
    <div className="app">
      <main className="main">
        <div className="top">
          <div className="top-brand" data-tauri-drag-region>
            <p className="brand-mark">OpenYourDesign</p>
          </div>
          <nav className="top-nav" aria-label="Main navigation">
            {rooms.map(([id, label, Icon]) => (
              <button
                key={id}
                className={view === "library" && scope === id ? "active" : ""}
                aria-current={
                  view === "library" && scope === id ? "page" : undefined
                }
                onClick={() => navigate(id)}
              >
                <Icon size={15} />
                {label}
              </button>
            ))}
            <button
              className={view === "settings" ? "active" : ""}
              aria-current={view === "settings" ? "page" : undefined}
              onClick={() => {
                setError("");
                setView("settings");
              }}
            >
              <Settings2 size={15} />
              Settings
            </button>
          </nav>
          <div className="top-actions">
            {view === "library" && (
              <>
                <label className="search">
                  <Search size={15} />
                  <input
                    ref={search}
                    value={query}
                    onChange={(e) => setQuery(e.target.value)}
                    placeholder="Search library"
                    aria-label="Search your library"
                    maxLength={240}
                  />
                  <kbd>⌘ K</kbd>
                </label>
              <button
                className="primary capture-action"
                onClick={() => showCapture()}
                title="Capture (⌘ N)"
              >
                <Plus size={16} /> Capture
              </button>
              </>
            )}
          </div>
        </div>
        {!modal && reportError}
        {view === "library" ? (
          <>
            <div className="library-bar">
              <div className="scope-chips" role="group" aria-label="Library scope">
                {[
                  ["all", "All"],
                  ["inbox", "Not analyzed"],
                  ...collections.map((c) => [c.id, c.name]),
                  ["trash", "Trash"],
                ].map(([id, label]) => (
                  <button
                    key={id}
                    type="button"
                    className="chip"
                    aria-pressed={scope === id}
                    onClick={() => navigate(id)}
                  >
                    {id === "trash" && <Trash2 size={12} />}
                    {label}
                  </button>
                ))}
                <button
                  type="button"
                  className="chip ghost"
                  aria-label="New collection"
                  title="New collection"
                  onClick={() => {
                    setError("");
                    setModal("collection");
                  }}
                >
                  <Plus size={12} />
                </button>
              </div>
              <div className="view-tools">
                {currentCollection && (
                  <>
                    <button type="button" className="text-action" onClick={() => setModal("rename-collection")}>
                      Rename
                    </button>
                    <button type="button" className="text-action" onClick={deleteCollection}>
                      Delete collection
                    </button>
                  </>
                )}
                {scope === "trash" && assets.length > 0 && (
                  <button type="button" className="text-action danger" disabled={working} onClick={emptyTrash}>
                    Empty Trash
                  </button>
                )}
                <select aria-label="Sort references" value={sort} onChange={(e) => setSort(e.target.value)}>
                  <option value="recent">Newest first</option>
                  <option value="oldest">Oldest first</option>
                  <option value="name">Name</option>
                  <option value="favorite">Favorites first</option>
                </select>
                <div className="layout-toggle" role="group" aria-label="Layout">
                  <button type="button" className="icon" aria-label="Grid layout" aria-pressed={layout === "grid"} onClick={() => setLayout("grid")}>
                    <LayoutGrid size={14} />
                  </button>
                  <button type="button" className="icon" aria-label="List layout" aria-pressed={layout === "list"} onClick={() => setLayout("list")}>
                    <List size={14} />
                  </button>
                </div>
              </div>
            </div>
            {chosen.length > 0 && (
              <div className="batch" role="status">
                <span>{chosen.length} selected</span>
                {scope === "trash" ? (
                  <button type="button" className="secondary compact" disabled={working}
                    onClick={() => updateMany({ deleted: false }, "Restored")}>
                    Restore
                  </button>
                ) : (
                  <>
                    <button type="button" className="secondary compact" disabled={working}
                      onClick={() => updateMany({ favorite: true }, "Added to Favorites")}>
                      Favorite
                    </button>
                    <select
                      aria-label="Move selected to collection"
                      value=""
                      disabled={working}
                      onChange={(e) => {
                        if (e.target.value === "__new") setModal("collection");
                        else if (e.target.value)
                          updateMany({ collection: e.target.value === "__none" ? "" : e.target.value }, "Collection updated");
                      }}
                    >
                      <option value="">Add to collection…</option>
                      {collections.map((c) => (
                        <option key={c.id} value={c.id}>{c.name}</option>
                      ))}
                      <option value="__none">Remove from collection</option>
                      <option value="__new">New collection…</option>
                    </select>
                    <button type="button" className="secondary compact" disabled={working} onClick={measureMany}>
                      Measure
                    </button>
                    <button type="button" className="secondary compact" disabled={working}
                      onClick={() => { setError(""); setView("kits"); }}>
                      Compose kit
                    </button>
                    <button
                      type="button"
                      className="secondary compact"
                      title="Prepare analysis tasks an MCP agent can read and submit"
                      onClick={() =>
                        void invoke<AnalysisTask[]>("prepare_analysis", {
                          ids: chosen,
                          edge: "original",
                        }).then((tasks) => {
                          void refresh();
                          setToast(
                            tasks.some((task) => task.reused)
                              ? "Saved analysis reused. No new model call."
                              : "Analysis tasks are ready. This app does not call a model.",
                          );
                        }).catch((e) => setError(String(e)))
                      }
                    >
                      Prepare for agent
                    </button>
                    <button type="button" className="secondary compact" disabled={working}
                      onClick={() => updateMany({ deleted: true }, "Moved to Trash")}>
                      Move to Trash
                    </button>
                  </>
                )}
                <button type="button" className="text-action" onClick={() => setChosen(sorted.map((a) => a.id))}>
                  Select all
                </button>
                <button type="button" className="text-action" onClick={() => setChosen([])}>
                  Clear
                </button>
              </div>
            )}
            {working && (
              <div className="progress" role="status">
                Working…
              </div>
            )}
            {sorted.length ? (
              <div
                className={`gallery ${layout}`}
                aria-label="Design gallery"
              >
                {sorted.map((a, index) => (
                  <article
                    className={a.id === selected ? "card selected" : "card"}
                    key={a.id}
                  >
                    <button
                      className="card-open"
                      aria-pressed={a.id === selected}
                      onClick={() => openAsset(a.id)}
                      onKeyDown={(e) => {
                        if (!["ArrowLeft", "ArrowRight"].includes(e.key))
                          return;
                        const next =
                          sorted[index + (e.key === "ArrowRight" ? 1 : -1)];
                        if (next) {
                          e.preventDefault();
                          openAsset(next.id);
                          document.getElementById(`card-${next.id}`)?.focus();
                        }
                      }}
                      id={`card-${a.id}`}
                    >
                      <Preview asset={a} />
                      <div className="card-info">
                        <strong>{a.title}</strong>
                        {analysisMark(a, taskFor(a.id)) && (
                          <small className="card-status">{analysisMark(a, taskFor(a.id))}</small>
                        )}
                      </div>
                    </button>
                    <label className="pick">
                      <input
                        type="checkbox"
                        checked={chosen.includes(a.id)}
                        aria-label={`Select ${a.title}`}
                        onChange={() =>
                          setChosen((ids) =>
                            ids.includes(a.id)
                              ? ids.filter((id) => id !== a.id)
                              : [...ids, a.id],
                          )
                        }
                      />
                    </label>
                    {!a.deleted && (
                      <button
                        className={`icon favorite ${a.favorite ? "starred" : ""}`}
                        title={a.favorite ? "Remove favorite" : "Favorite"}
                        aria-label={`${a.favorite ? "Unfavorite" : "Favorite"} ${a.title}`}
                        onClick={() =>
                          updateAsset(
                            a.id,
                            { favorite: !a.favorite },
                            a.favorite
                              ? "Removed from Favorites"
                              : "Added to Favorites",
                          )
                        }
                      >
                        <Star
                          size={15}
                          fill={a.favorite ? "currentColor" : "none"}
                        />
                      </button>
                    )}
                  </article>
                ))}
              </div>
            ) : (
              <div className="empty">
                <div className="empty-icon">
                  {scope === "trash" ? <Trash2 /> : <Archive />}
                </div>
                <h2>
                  {!ready
                    ? "Opening library…"
                    : query
                      ? "No matching references"
                      : scope === "all"
                        ? "Start your design library"
                        : `No references in ${scopeTitle}`}
                </h2>
                {ready && (
                  <>
                    <p>
                      {query
                        ? "Try a different title, tag, or note."
                        : scope === "all"
                          ? "Drop an image, paste a link, or choose a file to save your first reference. Connecting an AI provider is optional."
                          : scope === "trash"
                            ? "References you move to Trash appear here."
                            : "Saved references appear here when they match this view."}
                    </p>
                    {!query && scope === "all" && (
                      <>
                        <ol className="onboarding">
                          <li>Create this local library</li>
                          <li>Capture a first reference</li>
                          <li>Connect an AI provider when you want analysis</li>
                          <li>Measure or write guidance</li>
                          <li>Reuse the prompt in an agent</li>
                        </ol>
                        <div className="row">
                        <button
                          className="primary"
                          onClick={() => showCapture()}
                        >
                          <Plus size={16} />
                          Capture reference
                        </button>
                        <button
                          className="secondary"
                          disabled={working}
                          onClick={demo}
                        >
                          Load demo collection
                        </button>
                      </div>
                      </>
                    )}
                  </>
                )}
              </div>
            )}
          </>
        ) : view === "connections" ? (
          <section className="settings connections-settings">
            <header className="settings-heading connection-heading">
              <button className="connection-back" onClick={() => setView("settings")}>
                <ArrowLeft size={14} /> Settings
              </button>
              <span className="settings-eyebrow">CONNECTIONS</span>
              <h1>Connect your tools</h1>
              <p>Connect the tools you already use. Choose an analysis model when you capture.</p>
            </header>
            <div className="connection-content">
              <div className="connection-privacy">
                <span><ShieldCheck size={18} /></span>
                <div>
                  <strong>Five simple connections</strong>
                  <p>Local coding assistants show their installation status. ChatGPT and Claude open in your browser.</p>
                </div>
              </div>
              <section className="connection-group">
                <div className="provider-grid">
                  {providerCard("codex", "Codex")}
                  {providerCard("claude-code", "Claude Code")}
                  {providerCard("copilot", "GitHub Copilot")}
                  {providerCard("chatgpt", "ChatGPT")}
                  {providerCard("claude-web", "Claude")}
                </div>
              </section>
              {planText && (
                <section className="connection-plan">
                  <div><h2>Plan preview</h2><p>Review the local execution plan.</p></div>
                  <pre>{planText}</pre>
                </section>
              )}
            </div>
          </section>
        ) : view === "kits" ? (
          <section className="settings">
            <h1>Design kits</h1>
            <p>
              Assign each selected reference a role. Matching rules are kept
              with their source. Conflicting rules are listed and not merged.
            </p>
            {!chosen.length && (
              <p>Select references in the library, then return here.</p>
            )}
            <form
              className="stack"
              onSubmit={(event) => {
                event.preventDefault();
                void run(async () => {
                  await invoke("create_kit", {
                    name: kitName,
                    members: chosen.map((id) => ({
                      asset_id: id,
                      roles: [
                        { role: roles[id] || "overall", priority: 1 },
                      ],
                    })),
                    overrides: {},
                  });
                  setToast("Design kit saved");
                  setKitName("");
                });
              }}
            >
              <label>
                Kit name
                <input
                  value={kitName}
                  onChange={(e) => setKitName(e.target.value)}
                  required
                  maxLength={80}
                />
              </label>
              {chosen.map((id) => (
                <label key={id}>
                  {assets.find((asset) => asset.id === id)?.title || id}
                  <select
                    value={roles[id] || "overall"}
                    aria-label={`Role for ${id}`}
                    onChange={(e) =>
                      setRoles((currentRoles) => ({
                        ...currentRoles,
                        [id]: e.target.value,
                      }))
                    }
                  >
                    {[
                      "layout",
                      "components",
                      "colors",
                      "typography",
                      "imagery",
                      "motion",
                      "mood",
                      "branding",
                      "overall",
                    ].map((role) => (
                      <option key={role} value={role}>
                        {role}
                      </option>
                    ))}
                  </select>
                </label>
              ))}
              <button className="primary" disabled={!chosen.length || working}>
                Compose kit
              </button>
            </form>
          </section>
        ) : (
          <section className="settings settings-home">
            <header className="settings-heading">
              <span className="settings-eyebrow">WORKSPACE</span>
              <h1>Settings</h1>
              <p>Make this library feel right for the way you work.</p>
            </header>
            <div className="settings-content">
              <section className="settings-section" aria-labelledby="appearance-heading">
                <div className="settings-section-heading">
                  <h2 id="appearance-heading">Appearance</h2>
                  <p>Choose how OpenYourDesign looks on this Mac.</p>
                </div>
                <div className="appearance-control" role="group" aria-label="Appearance">
                  {(["system", "light", "dark"] as const).map((mode) => (
                    <button
                      type="button"
                      key={mode}
                      aria-pressed={theme === mode}
                      onClick={() => setTheme(mode)}
                    >
                      {mode === "system" ? "System" : mode === "light" ? "Light" : "Dark"}
                    </button>
                  ))}
                </div>
              </section>

              <section className="settings-section" aria-labelledby="library-heading">
                <div className="settings-section-heading">
                  <h2 id="library-heading">Your library</h2>
                  <p>Your references and guidance stay on this device.</p>
                </div>
                <div className="setting setting-location">
                  <div>
                    <h3>Storage location</h3>
                    <code>{storage}</code>
                  </div>
                  <span className="status"><Check size={14} /> On this Mac</span>
                </div>
                <div className="setting setting-action">
                  <div>
                    <h3>Backup</h3>
                    <p>Save a local copy of references, notes, and revision history.</p>
                  </div>
                  <button
                    className="secondary"
                    disabled={working}
                    onClick={() =>
                      void run(async () => {
                        if (await invoke<boolean>("backup")) setToast("Backup saved");
                      })
                    }
                  >
                    Create backup
                  </button>
                </div>
              </section>

              <section className="settings-section" aria-labelledby="tools-heading">
                <div className="settings-section-heading">
                  <h2 id="tools-heading">Workspace tools</h2>
                  <p>Connect an agent, combine references, or organize your library.</p>
                </div>
                <div className="settings-tools">
                  <button className="settings-tool" onClick={() => setView("connections")}>
                    <span className="settings-tool-icon"><Globe2 size={17} /></span>
                    <span><strong>Connections</strong><small>Analysis providers and agent access</small></span>
                    <span className="settings-chevron">›</span>
                  </button>
                  <button className="settings-tool" onClick={() => setView("kits")}>
                    <span className="settings-tool-icon"><LayoutGrid size={17} /></span>
                    <span><strong>Design kits</strong><small>Combine references by role</small></span>
                    <span className="settings-chevron">›</span>
                  </button>
                  <button className="settings-tool" onClick={() => navigate("trash")}>
                    <span className="settings-tool-icon"><Trash2 size={17} /></span>
                    <span><strong>Trash</strong><small>Restore removed references</small></span>
                    <span className="settings-chevron">›</span>
                  </button>
                  <button
                    className="settings-tool"
                    onClick={() => {
                      setError("");
                      setModal("collection");
                    }}
                  >
                    <span className="settings-tool-icon"><Plus size={17} /></span>
                    <span><strong>New collection</strong><small>Make a place for related references</small></span>
                    <span className="settings-chevron">›</span>
                  </button>
                  {collections.map((collection) => (
                    <button className="settings-tool" key={collection.id} onClick={() => navigate(collection.id)}>
                      <span className="settings-tool-icon"><Archive size={17} /></span>
                      <span><strong>{collection.name}</strong><small>Open collection</small></span>
                      <span className="settings-chevron">›</span>
                    </button>
                  ))}
                </div>
              </section>

              <section className="settings-section settings-demo" aria-labelledby="demo-heading">
                <div>
                  <h2 id="demo-heading">Try the sample library</h2>
                  <p>Explore six original references with example design guidance.</p>
                </div>
                <button className="secondary" onClick={demo} disabled={working}>
                  Load demo collection
                </button>
              </section>
            </div>
          </section>
        )}
        <footer>
          <span>Stored on this device</span>
          <span>
            {drag ? "Drop to import" : working ? "Saving changes…" : ""}
          </span>
        </footer>
      </main>
      {view === "library" && current && (
        <aside
          className="inspector"
          style={inspectorWidth ? { width: inspectorWidth } : undefined}
          aria-label="Design inspector"
        >
          <header>
            <span>Inspector</span>
            <button
              className="icon"
              aria-label="Close inspector"
              onClick={() => select("")}
            >
              <X size={18} />
            </button>
          </header>
          <div className="inspector-scroll">
            {current.kind === "image" ? (
              <button
                type="button"
                className="preview-open"
                aria-label="View larger"
                onClick={() => setLargePreview(true)}
              >
                <Preview key={current.id} asset={current} large />
              </button>
            ) : (
              <Preview key={current.id} asset={current} large />
            )}
            <div className="detail-title">
              <div>
                <h2>{current.title}</h2>
                <p>
                  {current.kind === "web" ? "Website" : "Image"}
                  {current.origin === "fixture"
                    ? " · Sample analysis"
                    : current.origin === "manual"
                      ? " · Manual analysis"
                      : current.origin === "codex"
                        ? " · Codex, imported"
                        : current.origin === "deterministic"
                          ? " · Measured"
                          : ""}
                </p>
              </div>
              {!current.deleted && (
                <button
                  className="text-action"
                  onClick={() => {
                    setError("");
                    setModal("edit");
                  }}
                >
                  Edit
                </button>
              )}
            </div>
            {current.deleted ? (
              <button
                className="primary"
                onClick={() =>
                  updateAsset(
                    current.id,
                    { deleted: false },
                    "Reference restored",
                  )
                }
              >
                Restore reference
              </button>
            ) : (
              <>
                <div className="quiet-actions">
                  <button className="text-action" onClick={() => {
                      if (!analysisModel.trim()) { setError("Capture에서 연결된 모델을 선택하세요."); setModal("capture"); return; }
                    void run(async () => {
                      const selectedModel = providerModels.find((item) => item.provider === analysisProvider && item.id === analysisModel);
                      const plan = await invoke<{blocked:boolean;reason:string;transmits:string[]}>("provider_plan", {provider:analysisProvider, model:analysisModel});
                      if (plan.blocked) throw new Error(plan.reason);
                      if (!window.confirm(`${selectedModel?.providerName || analysisProvider} · ${selectedModel?.name || analysisModel} 모델로 분석합니다. 다음 정보가 전송됩니다: ${plan.transmits.join(", ")}. 계속할까요?`)) return;
                      const updated = await invoke<Asset>("analyze_live", {id:current.id, provider:analysisProvider, model:analysisModel, approved:true});
                      setAssets(items => items.map(item => item.id === updated.id ? updated : item));
                      setToast("Analysis saved");
                    });
                  }}>
                    Analyze
                  </button>
                  <button
                    className="text-action"
                    onClick={() =>
                      void run(async () => {
                        const prompt = await invoke<string>("render_text", {id: current.id, format: "prompt"});
                        if (!prompt.trim()) throw new Error("Add design guidance before copying.");
                        await navigator.clipboard.writeText(prompt);
                        setToast("Prompt copied");
                      })
                    }
                  >
                    Copy prompt
                  </button>
                </div>
                {currentTask && (
                  <div className="quiet-actions">
                    <p>{analysisLabel(currentTask, Boolean(current.revision))}</p>
                    {!currentTask.authorized &&
                      (currentTask.status === "pending" || currentTask.status === "claimed") && (
                        <button
                          className="text-action"
                          onClick={() =>
                            void invoke<AnalysisTask>("authorize_analysis", { id: currentTask.id }).then(
                              (task) => {
                                setTasks((items) => items.map((item) => (item.id === task.id ? task : item)));
                                setToast("This task can be read and submitted. The app does not start Codex.");
                              },
                            )
                          }
                        >
                          Allow this task
                        </button>
                      )}
                    {["pending", "claimed", "review_required"].includes(currentTask.status) && (
                      <button
                        className="text-action"
                        onClick={() =>
                          void invoke("cancel_analysis", { id: currentTask.id }).then(() => refresh())
                        }
                      >
                        Cancel task
                      </button>
                    )}
                  </div>
                )}
                {currentTask &&
                  (currentTask.status === "review_required" || currentTask.status === "draft_submitted") && (
                    <AnalysisReview taskId={currentTask.id} onChanged={() => void refresh()} />
                  )}
                <div
                  className="tabs"
                  role="group"
                  aria-label="Reference detail views"
                >
                  {tabs.map((t) => (
                    <button
                      key={t}
                      aria-pressed={tab === t}
                      onClick={() => {
                        setHistory([]);
                        setTab(t);
                      }}
                    >
                      {t}
                    </button>
                  ))}
                </div>
                {tab === "Overview" && (
                  <div className="detail-body">
                    {current.summary && <p>{current.summary}</p>}
                    {current.palette.length > 0 && (
                      <section>
                        <h3>Observed palette</h3>
                        {swatches(current.palette, true)}
                      </section>
                    )}
                    {current.tags && (
                      <section>
                        <h3>Tags</h3>
                        <div className="tags">
                          {current.tags.split(", ").map((t) => (
                            <span key={t}>{t}</span>
                          ))}
                        </div>
                      </section>
                    )}
                    {current.note && (
                      <section>
                        <h3>Notes</h3>
                        <p className="prewrap">{current.note}</p>
                      </section>
                    )}
                    {current.source && (
                      <section>
                        <h3>Source URL</h3>
                        <p className="prewrap">{current.source}</p>
                        <p>
                          {current.evidence?.capture === "browser"
                            ? "Saved from your browser. OpenYourDesign did not render that page."
                            : current.kind === "image"
                              ? "This screenshot was supplied with the page URL. OpenYourDesign did not render that page."
                              : "Stored with this reference."}
                        </p>
                      </section>
                    )}
                    {!current.summary && (
                      <button
                        className="text-action"
                        onClick={() => {
                          setError("");
                          setModal("prompt");
                        }}
                      >
                        Write design guidance
                      </button>
                    )}
                  </div>
                )}
                {tab === "Prompt" && (
                  <div className="detail-body">
                    <div className="handoff-switch" role="group" aria-label="Agent context format">
                      {["prompt", "design-md"].map(value => (
                        <button key={value} type="button" aria-pressed={formatView === value}
                          onClick={() => setFormatView(value)}>
                          {value === "prompt" ? "Chat prompt" : "DESIGN.md"}
                        </button>
                      ))}
                    </div>
                    <p>{format === "prompt" ? "Paste into your agent’s chat for one task." : "Save in your project root for reusable design guidance."}</p>
                    <div className="quiet-actions">
                      <small role="status">{previewReady ? `${sheet.length.toLocaleString()} characters` : "Preparing…"}</small>
                      <button
                        className="text-action"
                        type="button"
                        disabled={!sheet.trim()}
                        onClick={() =>
                          void run(async () => {
                            await navigator.clipboard.writeText(sheet);
                            setToast(format === "prompt" ? "Prompt copied" : "DESIGN.md copied");
                          })
                        }
                      >
                        Copy
                      </button>
                    </div>
                    <pre className="prompt-copy">{sheet || (previewReady ? "Preview unavailable. Check your design guidance." : "")}</pre>
                  </div>
                )}
                {tab === "Tokens" && (
                  <div className="detail-body">
                    <h3>Observed pixel colors</h3>
                    {current.palette.length ? (
                      swatches(current.palette, true)
                    ) : (
                      <p>No pixel evidence available.</p>
                    )}
                    <p>Color roles are unassigned.</p>
                  </div>
                )}
                {tab === "Evidence" && (
                  <div className="detail-body">
                    <h3>Reference evidence</h3>
                    <p>
                      {current.width
                        ? `${current.width} × ${current.height} px`
                        : "No screenshot stored"}
                    </p>
                    {current.analysis?.fields &&
                      Object.entries(current.analysis.fields).map(
                        ([name, field]) => (
                          <p key={name}>
                            {name}: {field.source || "UNKNOWN"}
                            {field.text ? ` — ${field.text}` : ""}
                          </p>
                        ),
                      )}
                    {!!current.analysis?.conflicts?.length && (
                      <p>
                        {current.analysis.conflicts.length} evidence conflicts
                        kept the observed value.
                      </p>
                    )}
                    {Object.keys(current.evidence).length > 0 && (
                      <pre>{JSON.stringify(current.evidence, null, 2)}</pre>
                    )}
                  </div>
                )}
                {tab === "History" && (
                  <div className="detail-body">
                    <h3>Analysis revisions</h3>
                    {history.length ? (
                      history.map((r) => (
                        <details key={r.id}>
                          <summary>
                            {r.origin === "fixture" ? "Sample" : "Manual"} ·{" "}
                            {r.created}
                          </summary>
                          <p>{r.summary}</p>
                          <p className="prewrap">{r.prompt}</p>
                          <button
                            type="button"
                            className="secondary"
                            onClick={() =>
                              void run(async () => {
                                const asset = await invoke<Asset>(
                                  "restore_revision",
                                  { id: current.id, revision: r.id },
                                );
                                setAssets((items) =>
                                  items.map((item) =>
                                    item.id === asset.id ? asset : item,
                                  ),
                                );
                                setToast("Revision restored");
                              })
                            }
                          >
                            Restore this revision
                          </button>
                        </details>
                      ))
                    ) : (
                      <p>No analysis revisions yet.</p>
                    )}
                  </div>
                )}
              </>
            )}
          </div>
          {!current.deleted && (
            <div className="inspector-actions">
              <select
                aria-label="Export format"
                value={exportFormat}
                onChange={(e) => setExportFormat(e.target.value)}
              >
                <option value="design-md">DESIGN.md</option>
                <option value="tokens">Tokens JSON</option>
                <option value="prompt">
                  Prompt text
                </option>
                <option value="pack">Design Pack</option>
              </select>
              <button
                className="primary"
                disabled={exportFormat === "prompt" && !current.prompt}
                onClick={() => {
                  setError("");
                  void invoke<boolean>("export", {
                    id: current.id,
                    format: exportFormat,
                  })
                    .then((saved) => {
                      if (saved) setToast("Reference exported");
                    })
                    .catch((reason) => setError(String(reason)));
                }}
              >
                <ArrowDownToLine size={15} />
                Export
              </button>
              <button
                className="icon secondary"
                title="Move to Trash"
                aria-label="Move to Trash"
                onClick={() => {
                  setError("");
                  setModal("trash");
                }}
              >
                <Trash2 size={16} />
              </button>
            </div>
          )}
        </aside>
      )}
      {drag && (
        <div className="drop-overlay">
          <Upload size={30} />
          Drop to save images
        </div>
      )}
      {toast && (
        <div className="toast" role="status">
          <Check size={16} />
          {toast}
        </div>
      )}
      {modal && (
        <Dialog
          title={
            modal === "capture"
              ? "Add a reference"
              : modal === "collection"
                ? "New collection"
                : modal === "rename-collection"
                  ? "Rename collection"
                  : modal === "edit"
                  ? "Edit reference"
                  : modal === "trash"
                    ? "Move to Trash?"
                    : modal === "analysis"
                      ? "Import analysis"
                      : "Design guidance"
          }
          subtitle={
            modal === "capture"
              ? "Analyze a reference and save its design guidance."
              : modal === "prompt"
                ? "Every save creates a revision."
                : undefined
          }
          onClose={() => {
            if (!working) {
              setModal(null);
              setError("");
            }
          }}
        >
          {reportError}
          {modal === "capture" ? (
            <div className="capture-options">
              <section className="capture-model">
                <div>
                  <strong>Choose an analysis model</strong>
                  <p>Models from your connected accounts. OpenYourDesign asks before sending a reference.</p>
                </div>
                {modelsLoading ? (
                  <p className="model-picker-empty">Loading connected models…</p>
                ) : providerModels.length ? (
                  <div className="model-picker-list" role="group" aria-label="Connected models">
                    {providerModels.map((model) => {
                      const active = model.provider === analysisProvider && model.id === analysisModel;
                      return (
                        <button
                          type="button"
                          key={`${model.provider}:${model.id}`}
                          className={`model-picker-row ${active ? "selected" : ""}`}
                          disabled={working}
                          aria-pressed={active}
                          onClick={() => chooseModel(model)}
                        >
                          <span className="model-picker-radio" aria-hidden="true">{active ? "✓" : ""}</span>
                          <span className="model-picker-copy">
                            <span className="model-picker-title">{model.providerName}<span>·</span>{model.name}</span>
                            <span className="model-picker-description">{model.description}</span>
                          </span>
                          {model.isDefault && <span className="model-picker-default">Default</span>}
                        </button>
                      );
                    })}
                  </div>
                ) : (
                  <div className="model-picker-empty">
                    <strong>No connected image models yet</strong>
                    <p>{modelsError || "Connect ChatGPT/Codex or Claude Code from Settings → Connections, then reopen Capture."}</p>
                    <button type="button" className="text-action" onClick={() => { setModal(null); setView("connections"); }}>
                      Open Connections
                    </button>
                  </div>
                )}
              </section>
              <form className="capture-link-form" onSubmit={sendCapture}>
                <label className="capture-upload"
                  onDragOver={(event) => event.preventDefault()}
                  onDrop={(event) => {
                    event.preventDefault();
                    event.stopPropagation();
                    if (!working && event.dataTransfer.files[0]) setCaptureImage(event.dataTransfer.files[0]);
                  }}>
                  <span className="capture-upload-icon"><Image size={19} /></span>
                  <strong>{captureImage?.name || "Choose a reference image"}</strong>
                  <input type="file" aria-label="Reference image" accept="image/png,image/jpeg,image/webp"
                    disabled={working} onChange={(event) => {
                      if (event.target.files?.[0]) setCaptureImage(event.target.files[0]);
                    }} />
                </label>
                <label>
                  Website address
                  <input
                    name="url"
                    aria-label="Website URL"
                    defaultValue={pasted}
                    disabled={working}
                    placeholder="https://example.com"
                    maxLength={2048}
                  />
                </label>
                <p className="capture-note">Enter a link to capture the page, or attach an image to use as the reference.</p>
                {captureStage && <p role="status" className="capture-progress">{captureStage}</p>}
                <div className="dialog-actions">
                <button
                  className="secondary"
                  type="button"
                  disabled={working}
                  onClick={() => setModal(null)}
                >
                    Cancel
                </button>
                <button className="primary" disabled={working}>
                    {working ? "Analyzing…" : "Analyze"}
                </button>
                </div>
              </form>
            </div>
          ) : (
            <form onSubmit={saveForm}>
              {modal === "collection" && (
                <>
                  <label>
                    Collection name
                    <input name="name" autoFocus required maxLength={80} />
                  </label>
                  {chosen.length > 0 && (
                    <p>{chosen.length} selected reference{chosen.length === 1 ? "" : "s"} will be added.</p>
                  )}
                </>
              )}
              {modal === "rename-collection" && currentCollection && (
                <label>
                  Collection name
                  <input
                    name="name"
                    autoFocus
                    required
                    maxLength={80}
                    defaultValue={currentCollection.name}
                  />
                </label>
              )}
              {modal === "edit" && current && (
                <>
                  <label>
                    Title
                    <input
                      name="title"
                      defaultValue={current.title}
                      required
                      maxLength={240}
                    />
                  </label>
                  <label>
                    Tags
                    <input
                      name="tags"
                      defaultValue={current.tags}
                      placeholder="Minimal, editorial"
                      maxLength={500}
                    />
                  </label>
                  <label>
                    Collection
                    <select
                      name="collection"
                      defaultValue={current.collection || ""}
                    >
                      <option value="">None</option>
                      {collections.map((c) => (
                        <option key={c.id} value={c.id}>
                          {c.name}
                        </option>
                      ))}
                    </select>
                  </label>
                  <label>
                    Design type
                    <select
                      name="design_type"
                      defaultValue={current.design_type || "unknown"}
                    >
                      {[
                        "website",
                        "photography",
                        "illustration",
                        "branding",
                        "editorial",
                        "presentation",
                        "unknown",
                      ].map((type) => (
                        <option key={type} value={type}>
                          {type}
                        </option>
                      ))}
                    </select>
                  </label>
                  <label>
                    Page URL
                    <input
                      name="source_url"
                      defaultValue={
                        current.source.startsWith("http") ? current.source : ""
                      }
                      placeholder="https://example.com"
                      maxLength={2048}
                    />
                  </label>
                  <label>
                    Notes
                    <textarea
                      name="note"
                      defaultValue={current.note}
                      rows={4}
                      maxLength={8000}
                    />
                  </label>
                </>
              )}
              {modal === "prompt" && current && (
                <>
                  <label>
                    Summary
                    <textarea
                      name="summary"
                      rows={3}
                      defaultValue={current.summary || "Visual direction from this reference."}
                      required
                      maxLength={3000}
                    />
                  </label>
                  <label>
                    Prompt
                    <textarea
                      name="prompt"
                      rows={7}
                      defaultValue={current.prompt || ""}
                      placeholder="Describe the layout, type, color, and imagery an agent should reuse."
                      required
                      maxLength={12000}
                    />
                  </label>
                </>
              )}
              {modal === "trash" && (
                <p>You can restore {current?.title} from Trash.</p>
              )}
              {modal === "analysis" && (
                <>
                  <p>
                    Paste the JSON Codex wrote. A result that does not match the schema is
                    rejected and the saved reference stays as it is.
                  </p>
                  <label>
                    Result JSON
                    <textarea name="document" rows={8} required />
                  </label>
                  <label>
                    Model
                    <input name="model" placeholder="UNKNOWN" />
                  </label>
                  <label>
                    Duration
                    <input name="duration" placeholder="UNKNOWN" />
                  </label>
                  <label>
                    Usage
                    <input name="usage" placeholder="UNKNOWN" />
                  </label>
                </>
              )}
              <div className="dialog-actions">
                <button
                  className="secondary"
                  type="button"
                  disabled={working}
                  onClick={() => setModal(null)}
                >
                  Cancel
                </button>
                <button className="primary" disabled={working}>
                  {working
                    ? "Saving…"
                    : modal === "trash"
                      ? "Move to Trash"
                      : modal === "collection"
                        ? "Create collection"
                        : modal === "rename-collection"
                          ? "Rename"
                          : modal === "analysis"
                          ? "Import result"
                          : "Save changes"}
                </button>
              </div>
            </form>
          )}
        </Dialog>
      )}
      {largePreview && current && (
        <Dialog title={current.title} onClose={() => setLargePreview(false)}>
          <Preview asset={current} large />
        </Dialog>
      )}
      {paletteOpen && (
        <dialog className="palette" open aria-label="Command palette">
          <button type="button" onClick={() => showCapture()}>
            Capture reference
          </button>
          <button
            type="button"
            onClick={() => {
              setView("connections");
              setPaletteOpen(false);
            }}
          >
            Open connections
          </button>
          <button
            type="button"
            onClick={() => {
              setView("kits");
              setPaletteOpen(false);
            }}
          >
            Open design kits
          </button>
          <button type="button" onClick={() => setPaletteOpen(false)}>
            Close
          </button>
        </dialog>
      )}
    </div>
  );
}
createRoot(document.getElementById("root")!).render(<App />);
