use anyhow::{bail, Result};
use clap::Parser;
use oyd_library::{tokens, Asset, Library};
use rmcp::{
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::CallToolResult,
    tool, tool_handler, tool_router, ErrorData, ServerHandler, ServiceExt,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

#[derive(Parser)]
struct Args {
    #[arg(long)]
    library: PathBuf,
    #[arg(long)]
    collection: Option<String>,
    /// Allow analysis task reads and draft submission. Off unless this flag is present.
    #[arg(long, default_value_t = false)]
    analysis: bool,
    /// Allow personal style reads. Off unless this flag is present.
    #[arg(long, default_value_t = false)]
    style: bool,
}
#[derive(Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct Search {
    #[serde(default)]
    query: String,
    limit: Option<u32>,
    #[serde(default)]
    offset: u32,
    #[serde(default)]
    design_type: String,
    /// summary, standard, or full. Empty means summary.
    #[serde(default)]
    detail: String,
}
#[derive(Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct Design {
    id: String,
    /// Empty keeps the original summary. summary, standard, or full select a context level.
    #[serde(default)]
    detail: String,
}
#[derive(Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct StyleQuery {
    #[serde(default)]
    domain: String,
    #[serde(default)]
    scope: String,
    #[serde(default)]
    purpose: String,
}
#[derive(Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct PreferredSearch {
    #[serde(default)]
    query: String,
    #[serde(default)]
    domain: String,
    limit: Option<u32>,
}
#[derive(Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct PromptQuery {
    id: String,
    #[serde(default)]
    purpose: String,
}
#[derive(Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct KitId {
    id: String,
}

#[derive(Clone)]
struct Service {
    root: PathBuf,
    collection: Option<String>,
    tool_router: ToolRouter<Self>,
    client: Arc<Mutex<String>>,
    analysis: bool,
    style: bool,
}

fn summary(a: &Asset) -> Value {
    json!({"id":a.id,"title":a.title,"kind":a.kind,"tags":a.tags,"summary":a.summary,"revision_id":a.revision,"origin":a.origin})
}
type ToolResult = Result<CallToolResult, ErrorData>;

#[tool_router]
impl Service {
    fn read(
        &self,
        operation: impl FnOnce(Library) -> anyhow::Result<Value> + Send + 'static,
    ) -> impl std::future::Future<Output = ToolResult> {
        let root = self.root.clone();
        async move {
            tokio::task::spawn_blocking(move || operation(Library::read_only(root)?))
                .await
                .map_err(|_| ErrorData::internal_error("Read interrupted", None))?
                .map(CallToolResult::structured)
                .map_err(|_| {
                    ErrorData::invalid_params("Design unavailable or request invalid", None)
                })
        }
    }

    fn write(
        &self,
        operation: impl FnOnce(Library) -> anyhow::Result<Value> + Send + 'static,
    ) -> impl std::future::Future<Output = ToolResult> {
        let root = self.root.clone();
        async move {
            tokio::task::spawn_blocking(move || operation(Library::open(root)?))
                .await
                .map_err(|_| ErrorData::internal_error("Write interrupted", None))?
                .map(CallToolResult::structured)
                .map_err(|error| ErrorData::invalid_params(error.to_string(), None))
        }
    }

    fn one(
        &self,
        id: String,
        operation: impl FnOnce(Asset) -> anyhow::Result<Value> + Send + 'static,
    ) -> impl std::future::Future<Output = ToolResult> {
        let allowed = self.collection.clone();
        let root = self.root.clone();
        let lib_client = self.client.clone();
        self.read(move |lib| {
            let a = lib.get(&id, false)?;
            ensure_shared(&lib, &a, allowed.as_deref())?;
            log_tool(&root, "get", &client_name_from(&lib_client));
            operation(a)
        })
    }

    #[tool(
        description = "Search the approved collection. The default detail is summary: title, type, and a short line. Ask for standard or full only when the task needs rules or the contract. Forbidden: private collections, notes, file paths, and shell commands."
    )]
    async fn search_designs(&self, Parameters(p): Parameters<Search>) -> ToolResult {
        let scope = self.collection.clone();
        let root = self.root.clone();
        let client = self.client_name();
        let detail = if p.detail.is_empty() {
            "summary".to_owned()
        } else {
            p.detail.clone()
        };
        self.read(move |lib| {
            let query_scope = scope.clone().unwrap_or_else(|| "all".into());
            let designs = lib
                .search(
                    &p.query,
                    &query_scope,
                    p.limit.unwrap_or(20).clamp(1, 20),
                    p.offset.min(1000),
                    &p.design_type,
                    "",
                )?
                .into_iter()
                .filter(|asset| ensure_shared(&lib, asset, scope.as_deref()).is_ok())
                .map(|asset| oyd_library::context::design_context(&asset, &detail))
                .collect::<Vec<_>>();
            log_tool(&root, "search_designs", &client);
            Ok(json!({ "designs": designs }))
        })
        .await
    }

    #[tool(description = "Read a design summary and dimensions from the approved collection.")]
    async fn get_design(&self, Parameters(p): Parameters<Design>) -> ToolResult {
        let detail = p.detail.clone();
        self.one(p.id, move |a| {
            if detail.is_empty() {
                Ok(json!({"design":summary(&a),"width":a.width,"height":a.height}))
            } else {
                Ok(oyd_library::context::design_context(&a, &detail))
            }
        })
        .await
    }

    #[tool(description = "Read the latest reuse prompt and revision provenance.")]
    async fn get_design_prompt(&self, Parameters(p): Parameters<PromptQuery>) -> ToolResult {
        self.one(p.id, move |a| {
            let purpose = if p.purpose.is_empty() { "universal" } else { p.purpose.as_str() };
            if !matches!(purpose, "universal" | "web" | "image" | "ui" | "presentation" | "branding") {
                bail!("Unknown prompt");
            }
            let prompt = if purpose == "universal" {
                a.prompt.clone()
            } else {
                a.prompts.get(purpose).and_then(Value::as_str).map(str::to_owned)
            };
            Ok(json!({"prompt":prompt,"purpose":purpose,"revision_id":a.revision,"origin":a.origin}))
        })
        .await
    }

    #[tool(description = "Read observed pixel colors for an approved design.")]
    async fn get_design_tokens(&self, Parameters(p): Parameters<Design>) -> ToolResult {
        self.one(p.id, |a| Ok(tokens(&a))).await
    }

    #[tool(
        description = "Get reference metadata for an approved design. Original files are excluded."
    )]
    async fn get_reference(&self, Parameters(p): Parameters<Design>) -> ToolResult {
        self.one(p.id,|a| Ok(json!({"kind":a.kind,"width":a.width,"height":a.height,"has_visual":a.width.is_some()}))).await
    }

    #[tool(description = "Return metadata for the approved collection.")]
    async fn list_collections(&self) -> ToolResult {
        let scope = self.collection.clone();
        self.read(move |lib| {
            let collections = lib
                .shares()?
                .into_iter()
                .filter(|share| share.shared)
                .filter(|share| scope.as_ref().map(|id| id == &share.id).unwrap_or(true))
                .map(|share| json!({"id": share.id, "name": share.name}))
                .collect::<Vec<_>>();
            Ok(json!({ "collections": collections }))
        })
        .await
    }

    #[tool(
        description = "Read observed evidence for an approved design. Source URLs, notes, and file paths are omitted."
    )]
    async fn get_design_evidence(&self, Parameters(p): Parameters<Design>) -> ToolResult {
        self.one(p.id, |a| Ok(evidence_view(&a))).await
    }

    #[tool(
        description = "Read a small PNG preview of an approved design. The original file is not returned."
    )]
    async fn get_reference_preview(&self, Parameters(p): Parameters<Design>) -> ToolResult {
        let allowed = self.collection.clone();
        self.read(move |lib| {
            let a = lib.get(&p.id, false)?;
            ensure_shared(&lib, &a, allowed.as_deref())?;
            let collection = a.collection.as_deref().unwrap_or("");
            if !lib.preview_shared(collection)? {
                bail!("Preview is not shared");
            }
            let Some(bytes) = lib.thumbnail(&p.id)? else {
                bail!("Preview unavailable");
            };
            if bytes.len() > 700_000 {
                bail!("Preview is too large");
            }
            Ok(json!({"mime":"image/png","preview_base64":oyd_library::providers::base64_encode(&bytes)}))
        })
        .await
    }

    #[tool(description = "List design kits whose references are all in the approved collection.")]
    async fn list_design_kits(&self) -> ToolResult {
        let scope = self.collection.clone();
        self.read(move |lib| {
            let kits = lib
                .kits()?
                .into_iter()
                .filter(|kit| kit_visible(&lib, kit, scope.as_deref()))
                .map(|kit| json!({"id":kit.id,"name":kit.name}))
                .collect::<Vec<_>>();
            Ok(json!({"kits":kits}))
        })
        .await
    }

    #[tool(
        description = "Read one design kit when every member belongs to the approved collection."
    )]
    async fn get_design_kit(&self, Parameters(p): Parameters<KitId>) -> ToolResult {
        let scope = self.collection.clone();
        self.read(move |lib| {
            let kit = lib
                .kit(&p.id)
                .map_err(|_| anyhow::anyhow!("Out of scope"))?;
            if !kit_visible(&lib, &kit, scope.as_deref()) {
                bail!("Out of scope");
            }
            Ok(json!({"id":kit.id,"name":kit.name,"output":kit.output}))
        })
        .await
    }

    fn analysis_denied(&self) -> bool {
        !self.analysis
    }

    fn style_denied(&self) -> bool {
        !self.style
    }

    #[tool(
        description = "Read the shared personal style profile for one domain and scope. Allowed: explicit shared preferences and rules from shared collections. Forbidden: private collections, personal notes, file paths, unshared references, and shell commands. Current project requirements outrank this profile."
    )]
    async fn get_personal_style(&self, Parameters(p): Parameters<StyleQuery>) -> ToolResult {
        if self.style_denied() {
            return Err(ErrorData::invalid_params(
                "Personal style permission is off.",
                None,
            ));
        }
        let domain = if p.domain.is_empty() {
            "global".into()
        } else {
            p.domain
        };
        let scope = if p.scope.is_empty() {
            "global".into()
        } else {
            p.scope
        };
        let purpose = p.purpose;
        self.read(move |lib| {
            let profile = lib.style_profile(&domain, &scope, true)?;
            let _ = purpose;
            Ok(serde_json::to_value(&profile).unwrap_or(json!({})))
        })
        .await
    }

    #[tool(
        description = "List shared style preferences without private notes or file paths. Forbidden: unshared references and treating a search as a preference."
    )]
    async fn get_style_preferences(&self, Parameters(p): Parameters<StyleQuery>) -> ToolResult {
        if self.style_denied() {
            return Err(ErrorData::invalid_params(
                "Personal style permission is off.",
                None,
            ));
        }
        let domain = if p.domain.is_empty() {
            "global".into()
        } else {
            p.domain
        };
        let scope = if p.scope.is_empty() {
            "global".into()
        } else {
            p.scope
        };
        self.read(move |lib| {
            let profile = lib.style_profile(&domain, &scope, true)?;
            Ok(json!({
                "preferred": profile.preferred,
                "negative": profile.negative,
                "insufficient": profile.insufficient,
            }))
        })
        .await
    }

    #[tool(
        description = "Search favorite designs in shared collections. Returns summaries. Forbidden: private collections, notes, and file paths."
    )]
    async fn search_preferred_designs(
        &self,
        Parameters(p): Parameters<PreferredSearch>,
    ) -> ToolResult {
        if self.style_denied() {
            return Err(ErrorData::invalid_params(
                "Personal style permission is off.",
                None,
            ));
        }
        let scope = self.collection.clone();
        self.read(move |lib| {
            if !lib.style_shared()? {
                return Ok(json!({"designs": [], "sharing": "off"}));
            }
            let designs = lib
                .search(
                    &p.query,
                    "favorites",
                    p.limit.unwrap_or(20).clamp(1, 20),
                    0,
                    "",
                    "",
                )?
                .into_iter()
                .filter(|asset| ensure_shared(&lib, asset, scope.as_deref()).is_ok())
                .filter(|asset| {
                    p.domain.is_empty() || oyd_library::style::domain_of(asset) == p.domain
                })
                .map(|asset| oyd_library::context::design_context(&asset, "summary"))
                .collect::<Vec<_>>();
            Ok(json!({"designs": designs, "sharing": "on"}))
        })
        .await
    }

    #[tool(
        description = "List analysis tasks the user authorized. Allowed: task id, reference id, checksum, expiry, and status. Forbidden: reading images, submitting a draft, changing shares, deleting designs, or running commands."
    )]
    async fn list_pending_analyses(&self) -> ToolResult {
        if self.analysis_denied() {
            return Err(ErrorData::invalid_params(
                "Analysis permission is off. Read-only access cannot list analysis tasks.",
                None,
            ));
        }
        let root = self.root.clone();
        let client = self.client_name();
        self.write(move |lib| {
            let tasks = lib
                .analysis_tasks()?
                .into_iter()
                .filter(|task| {
                    task.authorized && matches!(task.status.as_str(), "pending" | "claimed")
                })
                .map(|task| {
                    json!({
                        "task_id": task.id,
                        "reference_id": task.reference_id,
                        "status": task.status,
                        "input_checksum": task.checksum,
                        "source_revision": task.source_revision,
                        "expires": task.expires,
                    })
                })
                .collect::<Vec<_>>();
            log_access(&root, "list_pending_analyses", &client, "analysis", true);
            Ok(json!({"tasks": tasks}))
        })
        .await
    }

    #[tool(
        description = "Read one authorized analysis task. Allowed: status, checksum, observed metadata, and the output schema. Forbidden: the image bytes, file paths, notes, cookies, and any write except claim."
    )]
    async fn get_analysis_task(&self, Parameters(p): Parameters<Design>) -> ToolResult {
        if self.analysis_denied() {
            return Err(ErrorData::invalid_params(
                "Analysis permission is off.",
                None,
            ));
        }
        let root = self.root.clone();
        let client = self.client_name();
        self.write(move |lib| {
            let task = lib.analysis_task(&p.id)?;
            if !task.authorized {
                bail!("Analysis authorization is off for this task");
            }
            log_access(&root, "get_analysis_task", &client, "analysis", true);
            Ok(json!({
                "task_id": task.id,
                "reference_id": task.reference_id,
                "status": task.status,
                "source_revision": task.source_revision,
                "input_checksum": task.checksum,
                "expires": task.expires,
                "schema_version": "2.0",
                "output": "fields for hierarchy, rhythm, color roles, typography, components, surface, imagery, and negative constraints. Mark each field INFERRED or UNKNOWN. Do not submit OBSERVED values or locked rules."
            }))
        })
        .await
    }

    #[tool(
        description = "Read the image and observed measurements for one authorized task. Allowed: that image, its checksum, palette, dimensions, and the current contract. Forbidden: other references, original project files, shell commands, and deletion."
    )]
    async fn get_analysis_input(&self, Parameters(p): Parameters<Design>) -> ToolResult {
        if self.analysis_denied() {
            return Err(ErrorData::invalid_params(
                "Analysis permission is off. Read-only access cannot read analysis images.",
                None,
            ));
        }
        let root = self.root.clone();
        let client = self.client_name();
        let value = self
            .write(move |mut lib| {
                let value = lib.analysis_input(&p.id)?;
                log_access(&root, "get_analysis_input", &client, "analysis", true);
                Ok(value)
            })
            .await?;
        let image = value
            .structured_content
            .as_ref()
            .and_then(|item| item.get("image_base64"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        let mut result = value;
        if let Some(content) = result
            .structured_content
            .as_mut()
            .and_then(Value::as_object_mut)
        {
            content.remove("image_base64");
        }
        if let Some(structured) = result.structured_content.clone() {
            result.content = vec![rmcp::model::ContentBlock::text(structured.to_string())];
        }
        if !image.is_empty() {
            result
                .content
                .push(rmcp::model::ContentBlock::image(image, "image/png"));
        }
        Ok(result)
    }

    #[tool(
        description = "Submit a draft analysis for one authorized task. The result argument is a JSON object, not a string. Allowed: schema 2.0 with INFERRED or UNKNOWN fields and flexible, negative, or unknown proposals. Forbidden: locked rules, overwriting the saved contract, shell commands, file writes, and a second submission."
    )]
    async fn submit_analysis_result(
        &self,
        Parameters(p): Parameters<AnalysisSubmit>,
    ) -> ToolResult {
        if self.analysis_denied() {
            return Err(ErrorData::invalid_params(
                "Analysis permission is off. A read-only client cannot submit a draft.",
                None,
            ));
        }
        let root = self.root.clone();
        let client = self.client_name();
        let result = serde_json::to_value(&p.result).map_err(|err| {
            ErrorData::invalid_params(format!("Analysis result must be an object: {err}"), None)
        })?;
        self.write(move |mut lib| {
            let outcome = lib.submit_analysis(&oyd_library::analysis::Submission {
                id: &p.task_id,
                reference_id: &p.reference_id,
                source_revision: &p.source_revision,
                checksum: &p.input_checksum,
                result: &result,
                model: &p.model,
                usage: &p.usage,
            });
            log_access(
                &root,
                "submit_analysis_result",
                &client,
                "analysis",
                outcome.is_ok(),
            );
            let task = outcome?;
            Ok(json!({"task_id": task.id, "status": task.status, "draft": true}))
        })
        .await
    }
}

#[derive(Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
struct AnalysisSubmit {
    task_id: String,
    reference_id: String,
    #[serde(default)]
    source_revision: String,
    input_checksum: String,
    result: AnalysisDraft,
    #[serde(default)]
    model: String,
    #[serde(default)]
    usage: String,
}

#[derive(Serialize, Deserialize, schemars::JsonSchema)]
struct AnalysisDraft {
    schema_version: String,
    design_type: String,
    fields: DraftFields,
    colors: Vec<DraftColor>,
    #[serde(default)]
    proposals: Vec<DraftProposal>,
}

#[derive(Serialize, Deserialize, schemars::JsonSchema)]
struct DraftFields {
    identity: DraftField,
    visual_intent: DraftField,
    mood: DraftField,
    typography: DraftField,
    spacing: DraftField,
    layout: DraftField,
    hierarchy: DraftField,
    components: DraftField,
    surface: DraftField,
    border: DraftField,
    iconography: DraftField,
    imagery: DraftField,
    motion: DraftField,
    responsive: DraftField,
    accessibility: DraftField,
    constraints: DraftField,
    domain_notes: DraftField,
}

#[derive(Serialize, Deserialize, schemars::JsonSchema)]
struct DraftField {
    /// INFERRED or UNKNOWN. OBSERVED is rejected.
    source: String,
    text: String,
}

#[derive(Serialize, Deserialize, schemars::JsonSchema)]
struct DraftColor {
    value: String,
    role: String,
    /// INFERRED or UNKNOWN.
    source: String,
}

#[derive(Serialize, Deserialize, schemars::JsonSchema)]
struct DraftProposal {
    id: String,
    /// flexible, negative, or unknown. locked is rejected.
    category: String,
    description: String,
    #[serde(default)]
    value: String,
}

fn kit_visible(lib: &Library, kit: &oyd_library::kits::Kit, pin: Option<&str>) -> bool {
    let Ok(members) =
        serde_json::from_value::<Vec<oyd_library::kits::KitMember>>(kit.members.clone())
    else {
        return false;
    };
    !members.is_empty()
        && members.iter().all(|member| {
            lib.get(&member.asset_id, false)
                .ok()
                .is_some_and(|asset| ensure_shared(lib, &asset, pin).is_ok())
        })
}

fn ensure_shared(lib: &Library, asset: &Asset, pin: Option<&str>) -> Result<()> {
    let Some(collection) = asset.collection.as_deref() else {
        bail!("Out of scope");
    };
    if pin.is_some_and(|id| id != collection) || !lib.is_shared(collection)? {
        bail!("Out of scope");
    }
    Ok(())
}

fn client_name_from(client: &Mutex<String>) -> String {
    client
        .lock()
        .map(|value| value.clone())
        .unwrap_or_else(|_| "unknown".to_owned())
}

impl Service {
    fn client_name(&self) -> String {
        client_name_from(&self.client)
    }
}

fn log_tool(root: &std::path::Path, tool: &str, client: &str) {
    log_access(root, tool, client, "shared", true);
}

fn log_access(root: &std::path::Path, tool: &str, client: &str, scope: &str, ok: bool) {
    if !matches!(
        tool,
        "search_designs"
            | "get"
            | "initialize"
            | "tools/list"
            | "list_pending_analyses"
            | "get_analysis_task"
            | "get_analysis_input"
            | "submit_analysis_result"
    ) {
        return;
    }
    let client: String = client
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        .take(40)
        .collect();
    let client = if client.is_empty() {
        "unknown"
    } else {
        &client
    };
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(root.join("mcp-access.log"))
    {
        use std::io::Write;
        let line = json!({"event": tool, "tool": tool, "client": client, "ok": ok, "scope": scope, "at": oyd_library::analysis::utc_now()});
        let _ = writeln!(file, "{line}");
    }
}

fn evidence_view(asset: &oyd_library::Asset) -> Value {
    let mut sources = serde_json::Map::new();
    if let Some(fields) = asset.analysis.get("fields").and_then(Value::as_object) {
        for (key, field) in fields {
            let source = field
                .get("source")
                .and_then(Value::as_str)
                .unwrap_or("UNKNOWN");
            if source == "OBSERVED" {
                sources.insert(key.clone(), field.clone());
            } else {
                sources.insert(key.clone(), json!({"source": source}));
            }
        }
    }
    json!({
        "design_type": asset.design_type,
        "width": asset.width,
        "height": asset.height,
        "palette": asset.palette,
        "sources": sources,
        "conflict_count": asset.analysis.get("conflicts").and_then(Value::as_array).map(Vec::len).unwrap_or(0),
    })
}

#[tool_handler(router = self.tool_router)]
impl ServerHandler for Service {
    async fn initialize(
        &self,
        request: rmcp::model::InitializeRequestParams,
        context: rmcp::service::RequestContext<rmcp::RoleServer>,
    ) -> Result<rmcp::model::InitializeResult, ErrorData> {
        if let Ok(mut client) = self.client.lock() {
            *client = request.client_info.name.clone();
        }
        log_tool(&self.root, "initialize", &request.client_info.name);
        context.peer.set_peer_info(request.clone());
        self.negotiate_initialize(&request)
    }

    async fn list_tools(
        &self,
        request: Option<rmcp::model::PaginatedRequestParams>,
        _context: rmcp::service::RequestContext<rmcp::RoleServer>,
    ) -> Result<rmcp::model::ListToolsResult, ErrorData> {
        log_tool(&self.root, "tools/list", &self.client_name());
        rmcp::handler::server::common::reject_cursor(request.as_ref())?;
        let mut tools = self.tool_router.list_all();
        if !self.analysis {
            tools.retain(|tool| {
                !matches!(
                    tool.name.as_ref(),
                    "list_pending_analyses"
                        | "get_analysis_task"
                        | "get_analysis_input"
                        | "submit_analysis_result"
                )
            });
        }
        if !self.style {
            tools.retain(|tool| {
                !matches!(
                    tool.name.as_ref(),
                    "get_personal_style" | "get_style_preferences" | "search_preferred_designs"
                )
            });
        }
        Ok(rmcp::model::ListToolsResult::with_all_items(tools))
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();
    if !args.library.is_absolute() {
        bail!("Use an absolute approved library path");
    }
    if let Some(collection) = &args.collection {
        uuid::Uuid::parse_str(collection)?;
        if !Library::read_only(args.library.clone())?
            .collections()?
            .iter()
            .any(|item| &item.id == collection)
        {
            bail!("Approved collection not found");
        }
    }
    let root = args.library.canonicalize()?;
    let server = Service {
        root,
        collection: args.collection,
        tool_router: Service::tool_router(),
        client: Arc::new(Mutex::new("unknown".to_owned())),
        analysis: args.analysis,
        style: args.style,
    };
    server
        .serve(rmcp::transport::stdio())
        .await?
        .waiting()
        .await?;
    Ok(())
}
