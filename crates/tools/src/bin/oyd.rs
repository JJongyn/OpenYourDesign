use anyhow::{bail, Result};
use clap::{Parser, Subcommand, ValueEnum};
use oyd_library::{
    capture::capture_fixture, default_root, intelligence, providers, render, web, write_new,
    Changes, Library,
};
use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

#[derive(Parser)]
#[command(version, about = "Local design reference library")]
struct Args {
    #[arg(long, global = true)]
    library: Option<PathBuf>,
    #[command(subcommand)]
    command: Action,
}

#[derive(Subcommand)]
enum Action {
    Import {
        file: PathBuf,
    },
    Link {
        title: String,
        url: String,
    },
    List {
        #[arg(long, default_value = "all")]
        scope: String,
        #[arg(long, default_value_t = 30)]
        limit: u32,
    },
    Search {
        query: String,
        #[arg(long, default_value = "all")]
        scope: String,
        #[arg(long, default_value_t = 30)]
        limit: u32,
    },
    Show {
        id: String,
    },
    Collections,
    Collection {
        name: String,
    },
    Assign {
        id: String,
        collection: String,
    },
    Bundle {
        id: String,
        #[arg(long)]
        out: PathBuf,
    },
    ImportAnalysis {
        id: String,
        file: PathBuf,
        #[arg(long, default_value = "")]
        model: String,
        #[arg(long, default_value = "")]
        duration: String,
        #[arg(long, default_value = "")]
        usage: String,
    },
    Analyze {
        id: String,
        #[arg(long)]
        provider: Provider,
        #[arg(long)]
        summary: Option<String>,
        #[arg(long)]
        prompt: Option<String>,
        #[arg(long)]
        model: Option<String>,
        #[arg(long)]
        approve: bool,
    },
    CaptureUrl {
        url: String,
        #[arg(long)]
        node: PathBuf,
        #[arg(long)]
        worker: PathBuf,
        #[arg(long)]
        mobile: bool,
    },
    EgressCheck {
        #[arg(long)]
        node: PathBuf,
        #[arg(long)]
        worker: PathBuf,
    },
    CaptureFixture {
        name: String,
        #[arg(long)]
        node: PathBuf,
        #[arg(long)]
        worker: PathBuf,
        #[arg(long)]
        mobile: bool,
    },
    Export {
        id: String,
        #[arg(long)]
        format: Format,
        #[arg(long)]
        out: PathBuf,
    },
    Doctor,
    Share {
        collection: String,
        #[arg(long)]
        preview: bool,
    },
    Unshare {
        collection: String,
    },
    Contract {
        id: String,
        #[arg(long)]
        rules: PathBuf,
    },
    McpInstall {
        #[arg(long)]
        config: PathBuf,
        #[arg(long)]
        server: PathBuf,
        #[arg(long)]
        approve: bool,
    },
    McpRemove {
        #[arg(long)]
        config: PathBuf,
        #[arg(long)]
        approve: bool,
    },
    HostManifest {
        #[arg(long)]
        extension_id: String,
        #[arg(long)]
        host: PathBuf,
        #[arg(long)]
        out: PathBuf,
    },
    McpConfig {
        #[arg(long)]
        server: PathBuf,
        #[arg(long)]
        collection: String,
        #[arg(long)]
        client: Client,
    },
    Backup {
        destination: PathBuf,
    },
    Restore {
        snapshot: PathBuf,
    },
    ImportPack {
        directory: PathBuf,
    },
}

#[derive(Clone, ValueEnum)]
enum Format {
    DesignMd,
    Tokens,
    Prompt,
    Pack,
}
#[derive(Clone, ValueEnum)]
enum Client {
    Claude,
    Codex,
    Copilot,
}
#[derive(Clone, ValueEnum)]
enum Provider {
    Manual,
    Fixture,
    Measured,
    Codex,
    Claude,
    Copilot,
    Openai,
    Anthropic,
}

fn json(value: &impl serde::Serialize) -> Result<()> {
    println!("{}", serde_json::to_string_pretty(value)?);
    Ok(())
}

fn main() -> Result<()> {
    let args = Args::parse();
    let path = args.library.map_or_else(default_root, Ok)?;
    match &args.command {
        Action::Doctor => return json(&oyd_library::providers::status()),
        Action::Restore { snapshot } => return oyd_library::portable::restore(snapshot, &path),
        _ => {}
    }
    let mut lib = Library::open(path)?;
    match args.command {
        Action::Import { file } => json(&lib.import_path(&file)?),
        Action::Link { title, url } => json(&lib.save_link(&title, &url)?),
        Action::List { scope, limit } => json(&lib.list("", &scope, limit)?),
        Action::Search {
            query,
            scope,
            limit,
        } => json(&lib.list(&query, &scope, limit)?),
        Action::Show { id } => json(&lib.get(&id, false)?),
        Action::Collections => json(&lib.collections()?),
        Action::Collection { name } => json(&lib.create_collection(&name)?),
        Action::Assign { id, collection } => json(&lib.update(
            &id,
            Changes {
                collection: Some(collection),
                ..Changes::default()
            },
        )?),
        Action::Bundle { id, out } => {
            intelligence::write_analysis_bundle(&lib, &id, &out)?;
            println!("{}", out.display());
            Ok(())
        }
        Action::ImportAnalysis {
            id,
            file,
            model,
            duration,
            usage,
        } => {
            let document = std::fs::read_to_string(&file)?;
            json(&intelligence::import_model_json(
                &mut lib,
                &id,
                &document,
                intelligence::ImportedRun {
                    model: &model,
                    duration: &duration,
                    usage: &usage,
                },
            )?)
        }
        Action::Analyze {
            id,
            provider,
            summary,
            prompt,
            model,
            approve,
        } => {
            let asset = lib.get(&id, false)?;
            let next = match provider {
                Provider::Manual => {
                    let (Some(summary), Some(prompt)) = (summary, prompt) else {
                        bail!("Manual analysis needs --summary and --prompt");
                    };
                    lib.revise(&id, &summary, &prompt, "manual")?
                }
                Provider::Fixture => {
                    let summary = format!(
                        "Fixture result for {}. This copy exercises local analysis and export.",
                        asset.title
                    );
                    let prompt = if asset.kind == "web" {
                        "Build a new interface with strong hierarchy and clear labels. Use measured evidence as reference and verify responsive behavior independently."
                    } else {
                        "Design a new image using the measured pixel palette. Choose subject, composition, and lighting for the new brief."
                    };
                    lib.revise(&id, &summary, prompt, "fixture")?
                }
                Provider::Measured => intelligence::apply_measured(&mut lib, &id)?,
                Provider::Codex => providers::run_analysis(
                    &mut lib,
                    &id,
                    "codex",
                    model.as_deref().unwrap_or(""),
                    approve,
                    &AtomicBool::new(false),
                )?,
                Provider::Claude => providers::run_analysis(
                    &mut lib,
                    &id,
                    "claude",
                    model.as_deref().unwrap_or(""),
                    approve,
                    &AtomicBool::new(false),
                )?,
                Provider::Copilot => providers::run_analysis(
                    &mut lib,
                    &id,
                    "copilot",
                    model.as_deref().unwrap_or(""),
                    approve,
                    &AtomicBool::new(false),
                )?,
                Provider::Openai => providers::run_analysis(
                    &mut lib,
                    &id,
                    "openai",
                    model.as_deref().unwrap_or(""),
                    approve,
                    &AtomicBool::new(false),
                )?,
                Provider::Anthropic => providers::run_analysis(
                    &mut lib,
                    &id,
                    "anthropic",
                    model.as_deref().unwrap_or(""),
                    approve,
                    &AtomicBool::new(false),
                )?,
            };
            json(&next)
        }
        Action::CaptureUrl {
            url,
            node,
            worker,
            mobile,
        } => json(&web::capture_public(
            &mut lib,
            &node,
            &worker,
            &url,
            mobile,
            &AtomicBool::new(false),
        )?),
        Action::EgressCheck { node, worker } => {
            json(&web::egress_check(&node, &worker, &AtomicBool::new(false))?)
        }
        Action::CaptureFixture {
            name,
            node,
            worker,
            mobile,
        } => json(&capture_fixture(&mut lib, &node, &worker, &name, mobile)?),
        Action::Export { id, format, out } => {
            let asset = lib.get(&id, false)?;
            match format {
                Format::Pack => oyd_library::portable::pack(&lib, &asset, &out),
                other => {
                    let name = match other {
                        Format::DesignMd => "design-md",
                        Format::Tokens => "tokens",
                        _ => "prompt",
                    };
                    write_new(&out, render(&asset, name)?.as_bytes())
                }
            }
        }
        Action::Backup { destination } => oyd_library::portable::backup(&lib, &destination),
        Action::ImportPack { directory } => {
            json(&oyd_library::portable::import_pack(&mut lib, &directory)?)
        }
        Action::Share {
            collection,
            preview,
        } => {
            lib.set_share(&collection, true, preview)?;
            json(&lib.shares()?)
        }
        Action::Unshare { collection } => {
            lib.set_share(&collection, false, false)?;
            json(&lib.shares()?)
        }
        Action::Contract { id, rules } => {
            let text = std::fs::read_to_string(rules)?;
            let rules: Vec<serde_json::Value> = serde_json::from_str(&text)?;
            json(&intelligence::save_contract(&mut lib, &id, &rules)?)
        }
        Action::McpInstall {
            config,
            server,
            approve,
        } => {
            if !approve {
                bail!("MCP registration needs --approve. Nothing was written.");
            }
            if !server.is_absolute() || !server.is_file() {
                bail!("Provide an absolute path to the built oyd-mcp executable");
            }
            let library = lib.root.canonicalize()?;
            let server = server
                .to_str()
                .ok_or_else(|| anyhow::anyhow!("Invalid path"))?;
            let args = [
                "--library",
                library
                    .to_str()
                    .ok_or_else(|| anyhow::anyhow!("Invalid path"))?,
            ];
            let block = format!(
                "[mcp_servers.openyourdesign]\ncommand = {}\nargs = {}\n",
                serde_json::to_string(server)?,
                serde_json::to_string(&args)?
            );
            let _backup = oyd_library::connect::install_codex_config(&config, &block)?;
            println!("{}", config.display());
            Ok(())
        }
        Action::McpRemove { config, approve } => {
            if !approve {
                bail!("Removing the MCP registration needs --approve. Nothing was written.");
            }
            let _backup = oyd_library::connect::remove_codex_server(&config)?;
            println!("{}", config.display());
            Ok(())
        }
        Action::HostManifest {
            extension_id,
            host,
            out,
        } => {
            if extension_id.len() != 32 || !extension_id.chars().all(|c| c.is_ascii_alphanumeric())
            {
                bail!("Enter the 32 character extension id");
            }
            if !host.is_absolute() {
                bail!("Use an absolute path to oyd-host");
            }
            let manifest = serde_json::json!({
                "name": "app.openyourdesign.host",
                "description": "OpenYourDesign capture host",
                "path": host,
                "type": "stdio",
                "allowed_origins": [format!("chrome-extension://{extension_id}/")]
            });
            write_new(&out, serde_json::to_string_pretty(&manifest)?.as_bytes())?;
            println!("{}", out.display());
            Ok(())
        }
        Action::McpConfig {
            server,
            collection,
            client,
        } => {
            if !server.is_absolute() || !server.is_file() {
                bail!("Provide an absolute path to the built oyd-mcp executable");
            }
            if !lib.collections()?.iter().any(|c| c.id == collection) {
                bail!("Collection not found");
            }
            let library = lib.root.canonicalize()?;
            let args = [
                "--library",
                library
                    .to_str()
                    .ok_or_else(|| anyhow::anyhow!("Invalid path"))?,
                "--collection",
                &collection,
            ];
            let server = server
                .to_str()
                .ok_or_else(|| anyhow::anyhow!("Invalid path"))?;
            match client {
                Client::Codex => {
                    println!(
                        "[mcp_servers.openyourdesign]\ncommand = {}\nargs = {}",
                        serde_json::to_string(server)?,
                        serde_json::to_string(&args)?
                    );
                    Ok(())
                }
                Client::Claude => json(
                    &serde_json::json!({"mcpServers":{"openyourdesign":{"type":"stdio","command":server,"args":args}}}),
                ),
                Client::Copilot => json(
                    &serde_json::json!({"mcpServers":{"openyourdesign":{"type":"local","command":server,"args":args,"tools":["*"]}}}),
                ),
            }
        }
        Action::Doctor | Action::Restore { .. } => unreachable!(),
    }
}
