# Connect Codex

OpenYourDesign can answer an agent that you already use. The app does not copy your Codex login, and it does not start a model call.

## What the agent can read

In Connections, turn Share on for the collections you want an agent to see. The default is off. A shared collection exposes the reference id, title, tags, overview, design prompt, tokens, and design kit. Turn Preview on separately if the agent may read the approved preview image. Original files are not included. The server has no delete or edit tools.

Unsharing a collection makes the next request fail. It does not erase anything the agent already received.

## Register the server

1. Use the `oyd-mcp` that ships beside the app executable. Connections fills that path in. Register stays off when the bundle is missing the server.
2. Open Connections and read the Codex block. It names the file, the other servers that will stay, and whether an OpenYourDesign entry already exists.
3. Check the approval box. Registration writes only the `openyourdesign` entry and saves the previous file as `config.toml.oyd-backup`. A later backup is `config.toml.oyd-backup-<time>`. The name keeps the original filename, so it is never `config.toml.toml.oyd-backup-…`. If Codex points at another install, the button label is “Update Codex path”.
4. In your normal Codex session, ask for a design from OpenYourDesign. A protocol test from this app is not the same as Codex calling the server.

The same screen can remove the OpenYourDesign entry after the approval box is checked. Other servers in the file stay. `oyd mcp-remove --config ~/.codex/config.toml --approve` removes only that entry.

## Libraries

Connections shows the app library, the Codex `--library` argument, and the browser host library. A difference is a configuration mismatch. Updating the path requires the approval checkbox and writes a backup first. Switching the app to the personal library is a separate approval. Sharing stays off for every collection until its own checkbox is on.

## Analysis drafts

Analysis tools are absent unless the Codex entry includes `--analysis`. That flag stays off until Allow analysis drafts is checked and registration is approved. Each reference still needs Allow this task in the inspector. A read-only server cannot submit a draft. Accept is what saves a revision. Locked rules stay as they are. Disconnect removes only the OpenYourDesign entry.

Claude Code, GitHub Copilot, and a generic client can use the printed snippet. Those files are not edited from this screen.

## Personal style

Personal style tools are a separate permission from collection sharing. They stay off unless the Codex entry includes `--style` and Personal style sharing is on in the app. The shared profile contains only preferences marked for sharing and rules from shared collections. Private notes, file paths, and unshared references stay out. Turning sharing off blocks the next read. It does not recall a profile an agent already received.

Search defaults to a short summary. Ask for `standard` or `full` only when the task needs rules or the contract. See [Personal style](STYLE.md).
