# Providers and agents (checked 2026-12-15)

Manual revisions use the local palette and reference. Sample collection and CLI fixture analysis store origin `fixture`. Neither uses an AI runtime.

| Provider | Machine inspection | Auth | Live vision, schema, model, usage and cost |
| --- | --- | --- | --- |
| Codex / ChatGPT | `codex-cli 0.175.0`; app-server `model/list` supplies the account catalog and image-capable models | Authenticated | Available after approval: ephemeral app-server thread with no MCP servers, shell, or dynamic tools. The file-read sandbox is not relied upon. |
| Claude Code / Claude | `2.1.289`; CLI `list_models` supplies the account catalog | Authenticated | BLOCKED: the CLI sandbox boundary is not verified. Models are hidden from Capture until isolation passes review. |
| GitHub Copilot CLI | Executable missing from checked paths | Unknown | BLOCKED. Image analysis is unavailable. |
| OpenAI API | Adapter present. Calls only `api.openai.com:443` after an explicit approval flag | Keychain item absent | BLOCKED pending credentials and a user-approved call |
| Anthropic API | Adapter present. Calls only `api.anthropic.com:443` after an explicit approval flag | Keychain item absent | BLOCKED pending credentials and a user-approved call |

The desktop uses filesystem-based executable detection. Auth state and live eligibility are separate. A CLI read-only option alone does not prove that shell, file and user-config reads are confined to the job. A live gate requires both verified job isolation and permission for the specific provider, data, and potential cost.

Model discovery uses the provider CLIs' account-owned catalogs without starting an image-analysis turn. Only providers whose status passes the isolation gate contribute models to Capture. Codex models are checked again before analysis. The image-analysis turn runs only after the user approves the selected account, model, and transmitted data. During this release check a Codex · GPT-6.3-Astra image analysis of the Apple homepage completed and saved a revision.

The app keeps provider discovery separate from analysis eligibility. For website references, Codex's ephemeral analysis thread receives one bounded browser tool and no shell, MCP, or filesystem tools. That tool operates through the local egress proxy and returns screenshots and page snapshots. Claude Code stays unable to browse directly until its CLI boundary is verified. This desktop flow follows Orca's account-catalog pattern, including Codex app-server model discovery and Claude Code's `list_models` control request. See [Orca's Claude/Codex model catalog](https://github.com/stablyai/orca/blob/main/src/shared/agent-session/options/catalog-providers/agent-session-option-catalog-claude-codex.ts) and [Claude model-list probe](https://github.com/stablyai/orca/blob/main/src/shared/agent-session/options/model-catalog/claude-model-list-probe.ts).

MCP clients are distinct from analysis providers. In 0.3.0 a collection is readable only after Share is stored in the library. The server checks that flag on every request, including when a collection id is also passed on the command line. Preview images need a separate flag. No client configuration file was edited during this build. The Connections installer and `oyd mcp-install` write only after `--approve`, keep other servers, and save a backup. A protocol test client passed search and get and was logged. That client is not a Codex session. Codex CLI 0.175.0 was used in 0.2.1 for one user-mediated analysis and two generation runs. It was not given an MCP server in 0.3.0.

[Codex CLI reference](https://learn.chatgpt.com/docs/cli/reference) · [Claude Code MCP configuration](https://code.claude.com/docs/en/mcp) · [Copilot MCP configuration](https://docs.github.com/en/copilot/how-tos/copilot-cli/customize-copilot/add-mcp-servers)
