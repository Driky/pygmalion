# MCP servers in Rust: headless, attached to a running app, and returning images

Research for [#6](https://github.com/Driky/pygmalion/issues/6). Sources read on **2026-12-21**. Client limits and SDK versions change often, so recheck them before relying on a number. Statements marked **Inference** are conclusions drawn here. Gaps are listed under [Not verified](#not-verified).

## Short answer

- **SDK**: use `rmcp`, the official Rust SDK. It is Apache-2.0 and implements the current specification (2026-07-28) and the older ones.
- **Connection**: agents launch one stdio command, for example `pygmalion mcp`. It works headless on a file, or relays to the running app over a Unix socket (a named pipe on Windows). Xcode, Unity, Paper and pen.dev all use this relay shape, and Paper moved to it from a localhost HTTP server.
- **Images**: return PNG as an MCP `image` block. Claude Code, Codex and Cursor (whose docs now redirect to Grok Build) document or implement this. Keep a default frame near 1456x819 px.
- **Long exports**: report progress on the call, and return a Task only when the client declares support. Also offer plain "start" and "status" tools, or accept that some clients time out.
- **Do not depend on** resources, sampling, roots, logging, or sessions. Clients support resources unevenly, the next three are deprecated, and sessions are gone.

## 1. The specification changed shape in July 2026

The current revision is **2026-07-28**. As of 2026-12-18 the draft after it holds only small changes ([draft changelog](https://modelcontextprotocol.io/specification/draft/changelog)). Older articles and examples describe a different protocol. What matters here, all from the [2026-07-28 changelog](https://modelcontextprotocol.io/specification/2026-07-28/changelog):

| Change | Effect on Pygmalion |
| --- | --- |
| No `initialize` handshake. Each request carries its version and client capabilities. | The server must not store per-connection state. |
| No protocol sessions. | "The current Diagram" must be an explicit argument. |
| Servers no longer send requests to clients. They return `input_required` and the client retries the call. | Asking the user a question mid-call is a retry, so an operation must not be applied before the answer arrives. |
| Tasks moved from the core to an extension. | Long exports have a standard form, but it is optional for clients. |
| Roots, Sampling and Logging are deprecated. | Do not build on them. |

The specification's own advice for stateful tools is to [return a handle and take it back as an argument](https://modelcontextprotocol.io/specification/2026-07-28/server/tools#stateful-tools). It also says the tool list [must not vary per connection, or as a side effect of other requests](https://modelcontextprotocol.io/specification/2026-07-28/server/tools#capabilities).

**Inference**: headless and attached modes should offer the same tool list, and tools should name the Diagram they act on.

Old clients still matter. A server may [support both eras on one process](https://modelcontextprotocol.io/specification/2026-07-28/basic/versioning#backward-compatibility-with-initialization-based-versions), while a modern-only server fails with an older client. Codex's source still [defaults to the older handshake](https://github.com/openai/codex/blob/927d8ba2f91af85b9d8d87299693df3791c7a184/codex-rs/rmcp-client/src/protocol_mode.rs) in its policy type, so both eras are needed today.

## 2. Rust SDKs

Figures from the [crates.io API](https://crates.io/api/v1/crates/rmcp), 2026-12-21. "Recent" is crates.io's 90-day download count.

| Crate | Version | Released | Licence | Recent downloads | Notes |
| --- | --- | --- | --- | --- | --- |
| [`rmcp`](https://github.com/modelcontextprotocol/rust-sdk) | 3.16.0 | 2026-12-17 | Apache-2.0 | 40.7 M | Official SDK |
| [`rust-mcp-sdk`](https://github.com/rust-mcp-stack/rust-mcp-sdk) | 2.2.0 | 2026-12-20 | MIT | 104 k | Claims full 2026-07-28 conformance |
| [`pmcp`](https://github.com/paiml/pmcp) | 2.27.0 | 2026-12-17 | MIT | 87 k | Not examined further |
| [`tower-mcp`](https://github.com/joshrotenberg/tower-mcp) | 0.30.4 | 2026-12-16 | MIT OR Apache-2.0 | 34 k | Pre-1.0 |
| [`turbomcp`](https://github.com/Epistates/turbomcp) | 4.0.0-rc.2 | 2026-12-16 | MIT | 32 k | Latest is a release candidate |

### `rmcp` in detail

- **Conformance**: its [roadmap](https://github.com/modelcontextprotocol/rust-sdk/blob/0515140c5ba73d415db01f6f96c9170b90cad0d4/ROADMAP.md) reports 100% on the 2025-11-25 and 2026-07-28 suites. The Tasks extension scenarios are listed there as 9 expected failures, so test Tasks against real clients.
- **Real use**: Codex [depends on it](https://github.com/openai/codex/blob/927d8ba2f91af85b9d8d87299693df3791c7a184/codex-rs/Cargo.toml) as a client.
- **Transports**: [stdio, streamable HTTP and in-process](https://github.com/modelcontextprotocol/rust-sdk/blob/0515140c5ba73d415db01f6f96c9170b90cad0d4/README.md#transports). Any async byte stream also works, with official examples for a [Unix socket](https://github.com/modelcontextprotocol/rust-sdk/blob/0515140c5ba73d415db01f6f96c9170b90cad0d4/examples/transport/src/unix_socket.rs) and a [named pipe](https://github.com/modelcontextprotocol/rust-sdk/blob/0515140c5ba73d415db01f6f96c9170b90cad0d4/examples/transport/src/named-pipe.rs).
- **Churn**: 3.0.0 shipped on 2026-07-28 and 3.16.0 on 2026-12-17. [Semver is promised](https://github.com/modelcontextprotocol/rust-sdk/blob/0515140c5ba73d415db01f6f96c9170b90cad0d4/VERSIONING.md), but major versions have followed the specification. Keep `rmcp` types out of the core library.
- **Security record**: [eight advisories](https://github.com/modelcontextprotocol/rust-sdk/security/advisories) in 2026, all on the HTTP or OAuth paths. One was a [DNS rebinding hole in the HTTP server](https://github.com/modelcontextprotocol/rust-sdk/security/advisories/GHSA-89vp-x53w-74fx), fixed in 1.4.0. Stdio and sockets avoid that code.
- **HTTP default to know about**: `Host` is checked by default, but [`Origin` is not](https://github.com/modelcontextprotocol/rust-sdk/blob/0515140c5ba73d415db01f6f96c9170b90cad0d4/crates/rmcp/src/transport/streamable_http_server/tower.rs) until `enforce_origin_validation()` or an allow list is set. The specification [requires the check](https://modelcontextprotocol.io/specification/2026-07-28/basic/transports/streamable-http#security-&-endpoint).
- **Licence**: the crate declares Apache-2.0. The repository's [LICENSE](https://github.com/modelcontextprotocol/rust-sdk/blob/0515140c5ba73d415db01f6f96c9170b90cad0d4/LICENSE) says some older contributions remain MIT. Both fit the project's licence rule.

### Fit with GPUI

`rmcp` runs on Tokio, and GPUI has its own executor. Zed publishes [`gpui_tokio`](https://github.com/zed-industries/zed/tree/424843ec7fd80495be12ed3d7daaa4f4dbc4dacf/crates/gpui_tokio) under Apache-2.0 to bridge them. Zed's own in-app MCP server, [`context_server`](https://github.com/zed-industries/zed/blob/424843ec7fd80495be12ed3d7daaa4f4dbc4dacf/crates/context_server/src/listener.rs), listens on a Unix socket and runs tool handlers on GPUI's side. That crate is **GPL-3.0-or-later**, so its code cannot be used.

**Inference**: run the socket server on a Tokio thread and pass operations to the GPUI thread over a channel. Avoid `rmcp`'s `local` feature for non-`Send` handlers, because it [disables the HTTP server](https://github.com/modelcontextprotocol/rust-sdk/blob/0515140c5ba73d415db01f6f96c9170b90cad0d4/crates/rmcp/src/transport.rs#L151).

### Check performed

A throwaway program on `rmcp` 3.16.0 (Rust 1.93, macOS) served one tool returning text and a PNG, in two ways: directly over stdio, and from a Unix socket through a stdio process that only copied bytes. Both answered a 2025-11-25 `initialize` client and a 2026-07-28 `server/discover` client, and all four image results matched. It used hand-written messages, not a real agent, and did not involve GPUI.

## 3. Transports

The two standard transports are [stdio and streamable HTTP](https://modelcontextprotocol.io/specification/2026-07-28/basic/transports). Custom ones over sockets are allowed and should reuse stdio's line framing.

| Option | Headless | Attach to a running app | Main problem |
| --- | --- | --- | --- |
| **stdio** | Natural fit: the client starts and stops the process | Impossible directly, since the client starts a new process | Needs a relay to attach |
| **stdio relay to a local socket** | Same command | Yes | One more process, plus app discovery |
| **HTTP on 127.0.0.1** | Needs a daemon | Yes | Fails when the app is closed; port conflicts; needs `Origin` checks and a token |
| **Agent connects to the socket itself** | No | Yes | Poor client support |

- For local servers, the MCP security guide says to [use stdio, or restrict HTTP with a token or a Unix socket](https://modelcontextprotocol.io/docs/2026-07-28/tutorials/security/security_best_practices#local-mcp-server-compromise).
- VS Code can connect to [HTTP over a Unix socket or named pipe](https://code.visualstudio.com/docs/agents/reference/mcp-configuration). The [Claude Code](https://code.claude.com/docs/en/mcp) and [Codex](https://learn.chatgpt.com/docs/extend/mcp) pages describe no such option.
- Claude Desktop's documented package for local servers is an [MCPB bundle, which runs over stdio](https://claude.com/docs/connectors/building/mcpb). Connectors added by URL [cannot resolve to a loopback address](https://claude.com/docs/connectors/building/troubleshooting). HTTP on localhost would therefore miss Claude Desktop chat.

## 4. How existing desktop apps do it

| App | Connection | Discovery and setup | Permission |
| --- | --- | --- | --- |
| [Xcode](https://developer.apple.com/documentation/xcode/giving-external-agents-access-to-xcode) | stdio command `xcrun mcpbridge` | Fixed command | App setting (Never, While Xcode is Open, Always), plus alerts when an agent connects and is active |
| [Unity](https://docs.unity3d.com/Packages/com.unity.ai.assistant@2.7/manual/integration/unity-mcp-overview.html) | stdio relay to a Unix socket or named pipe | Relay in `~/.unity/relay/`; [targets an instance](https://docs.unity3d.com/Packages/com.unity.ai.assistant@2.7/manual/integration/unity-mcp-get-started.html) by project path or PID | First connection waits for Accept or Deny in the app, then is remembered; each tool can be disabled |
| [Paper](https://paper.design/docs/mcp) | stdio command `paper mcp`; older localhost HTTP still served | "Add to {agent}" buttons in the app | None documented in the app; the agent asks |
| [pen.dev](https://docs.pencil.dev/getting-started/ai-integration) | stdio server to a Unix socket or named pipe | Per-client toggles in Settings | None documented |
| [Figma desktop](https://developers.figma.com/docs/figma-mcp-server/local-server-installation) | HTTP at `127.0.0.1:3845/mcp` | Fixed port, manual setup per client | Off until enabled in the app |
| [JetBrains IDEs](https://www.jetbrains.com/help/idea/mcp-server.html) | stdio, SSE or HTTP | Auto-Configure per client | Off until enabled with a warning; per-tool toggles; separate "brave mode" for commands |
| [Chrome DevTools](https://github.com/ChromeDevTools/chrome-devtools-mcp/blob/main/docs/advanced-usage.md#connecting-to-a-running-chrome-instance) | stdio; starts its own Chrome or attaches with `--autoConnect` | Finds the default profile | Enabled in Chrome, then a dialog per connection request |
| [Blender (community add-on)](https://github.com/ahujasid/blender-mcp) | stdio server to a TCP port | Installer edits client configs | Its README warns that the socket has no authentication |

Three lessons:

1. **Paper explains why it left HTTP.** HTTP worked only while the app was open. With the relay, agents [see the tools even when the app is closed](https://paper.design/docs/mcp), so new chats start instead of failing.
2. **pen.dev is the closest precedent.** Its [CLI](https://docs.pencil.dev/for-developers/pencil-cli) runs the editor engine headless on a file, or connects to the running app with `--app`, using the same tools. It warns users to check which document is active, and its MCP docs list [an agent using the wrong document](https://docs.pencil.dev/getting-started/ai-integration) as a known problem.
3. **Consent sits in the app.** Client prompts protect the user from the agent. They do not protect the app from other local processes.

## 5. Images

A tool result can mix [text, image, audio, resource links and embedded resources](https://modelcontextprotocol.io/specification/2026-07-28/server/tools#tool-result). An image is base64 data with a MIME type.

| Client | Images from tools | Size of results | Call time limit | Tool count |
| --- | --- | --- | --- | --- |
| [Claude Code](https://code.claude.com/docs/en/mcp) | PNG, JPEG, GIF, WebP shown inline, scaled if needed. The original is saved to a file (v2.1.283+). | 25,000 tokens by default, images included. Text over 50,000 characters goes to a file. HTTP responses stop at 16 MiB. | About 28 h. Idle limit: 30 min on stdio, 5 min on HTTP. Calls over 2 min move to the background. | No fixed cap. Tools are loaded on demand. |
| [Claude.ai and Desktop](https://claude.com/docs/connectors/building) | Supported | About 150,000 characters | 240 s | Not stated |
| Codex | [Converted to model image input](https://github.com/openai/codex/blob/927d8ba2f91af85b9d8d87299693df3791c7a184/codex-rs/protocol/src/models/mcp_content.rs) at "high" detail | Token budget, settable per tool | [Docs](https://learn.chatgpt.com/docs/extend/mcp) say 60 s; [source](https://github.com/openai/codex/blob/927d8ba2f91af85b9d8d87299693df3791c7a184/codex-rs/codex-mcp/src/rmcp_client.rs) says 300 s | Not stated |
| VS Code | Not confirmed in the pages read | Not stated | Not stated | [128 per request](https://code.visualstudio.com/docs/agents/run/tools) in Local sessions |
| [Cursor, whose docs redirect to Grok Build](https://docs.grok.com/build/agents-window/mcp) | Attached to the chat and analysed if the model can | Not stated | Not stated | Not stated |

The Claude figures come from pages written about [remote connectors](https://claude.com/docs/connectors/building). Whether they apply equally to a local MCPB bundle is not stated.

**Model limits.** For Claude, from the [vision guide](https://platform.claude.com/docs/en/build-with-claude/vision):

- At most 8000x8000 px and 10 MB (base64) per image on the Claude API. With more than 20 images in a request, stay under 3000 px per side.
- Cost is one token per 28x28 px patch. Newer models accept up to 2576 px on the long edge, others 1568 px. Larger images are scaled down.
- A 1920x1080 frame costs 2,691 tokens on newer models. On others it is reduced to 1456x819, at 1,560 tokens.

**Inference, for rendered frames:**

- Default to about 1456x819 for a 16:9 frame. It passes unscaled on every Claude tier.
- Offer a crop or an Element target for detail, rather than larger frames. Small labels become unreadable when a client scales the image.
- To show motion, offer one contact sheet of several labelled times. Images accumulate in the conversation and count towards the 20-image threshold.
- Return a short text block beside each image: Diagram, time, size, and visible Element ids.
- Never return video in a result. Write the MP4 or GIF to disk and return its path.
- `rmcp` drops an incoming message over [16 MiB](https://github.com/modelcontextprotocol/rust-sdk/blob/0515140c5ba73d415db01f6f96c9170b90cad0d4/crates/rmcp/src/transport/async_rw.rs) by default. This applies to a relay that parses messages, but frames at the sizes above stay far below it.

**Tool count.** Anthropic says selection accuracy drops [beyond 30 to 50 available tools](https://platform.claude.com/docs/en/agents-and-tools/tool-use/tool-search-tool) when all are loaded. JetBrains hides some tools behind a router, and pen.dev exposes a handful of tools with one general `execute`. **Inference**: agent parity should not mean one tool per UI action. Aim for fewer than about 30, with a batch-edit tool that takes a list of operations.

**Descriptions.** Claude Code cuts server instructions at [4,096 characters](https://code.claude.com/docs/en/mcp#tool-search-for-mcp-server-authors). Codex asks that the [first 512](https://learn.chatgpt.com/docs/extend/mcp) stand alone.

## 6. Beyond tools

| Feature | What it offers | Client support | Use it? |
| --- | --- | --- | --- |
| [Progress](https://modelcontextprotocol.io/specification/2026-07-28/basic/patterns/progress) | Value, total and message during a call, if the client sent a token | Resets Claude Code's idle limit. Codex's handler [only logs it](https://github.com/openai/codex/blob/927d8ba2f91af85b9d8d87299693df3791c7a184/codex-rs/rmcp-client/src/logging_client_handler.rs). | Yes, it is cheap |
| [Cancellation](https://modelcontextprotocol.io/specification/2026-07-28/basic/patterns/cancellation) | Stops a running call | Part of the core | Yes, for exports |
| [Tasks extension](https://modelcontextprotocol.io/extensions/tasks/overview) | The call returns a handle, and the client polls | [Support matrix](https://modelcontextprotocol.io/extensions/client-matrix): Claude Code and claude.ai yes; Claude Desktop, VS Code, ChatGPT and Cursor not listed | Optional layer |
| [Elicitation](https://modelcontextprotocol.io/specification/2026-07-28/client/elicitation) | A form or link shown to the user mid-call | [Claude Code](https://code.claude.com/docs/en/mcp#respond-to-mcp-elicitation-requests), VS Code, Cursor. No one answers in unattended runs. | Not for safety checks |
| [Resources](https://modelcontextprotocol.io/specification/2026-07-28/server/resources) | Readable, subscribable URIs, chosen by the application rather than the model | Claude Code uses `@` mentions. Copilot [advises returning content from tools](https://code.visualstudio.com/api/extension-guides/ai/mcp#resources). Claude.ai has no subscriptions. | Later, as an extra |
| [Tool annotations](https://modelcontextprotocol.io/specification/2026-07-28/schema#toolannotations) | `readOnlyHint`, `destructiveHint` and others | Codex's `writes` mode [prompts only for tools not marked read-only](https://learn.chatgpt.com/docs/extend/mcp) | Yes, on every tool |
| [MCP Apps](https://modelcontextprotocol.io/extensions/apps/overview) | Interactive HTML inside the chat | Claude, VS Code, Cursor, ChatGPT; not Claude Code | Not in v1 |

A Task on a stdio server [ends when Claude Code exits](https://code.claude.com/docs/en/mcp#exit-clear-or-resume-while-an-mcp-task-runs), because its process stops. **Inference**: an attached export can outlive the agent if the app owns the job. A headless one cannot, unless it is detached.

## 7. What this means for the waiting decisions

The decisions belong to [#14](https://github.com/Driky/pygmalion/issues/14), with effects on #12, #8 and packaging.

### A. How agents connect

1. **One stdio command that relays or runs headless (recommended).** One configuration works in every client examined, with no open port, and the tools stay visible when the app is closed.
2. **HTTP server inside the app, plus a separate headless command.** No relay to write, but two configurations, port and `Origin` handling, and no route into Claude Desktop chat.
3. **Headless only, with the app watching the file.** Simplest, but it does not meet the settled requirement to work against the running app, and it cannot see unsaved changes.

For option 1, prefer a relay that understands MCP over one that only copies bytes. It can answer while the app is closed, and choose a mode per Diagram.

### B. How the two modes relate

1. **Automatic per Diagram (recommended).** If a running app has the Diagram open, send the operation there. Otherwise open the file headless. Every result says which mode was used.
2. **Chosen by flag.** Predictable, but a headless agent can then write to a file that is open in the app.

Option 1 narrows the conflict in #12 but does not remove it. Two headless processes, or a copy of the app that cannot be found, still need a file lock or a revision check.

### C. Permissions

1. **Consent in the app plus client prompts (recommended).** Off by default, enabled in Settings, first connection approved and remembered, with a visible sign when an agent is active. The socket lives in a directory only the user can read.
2. **Client prompts only.** Less work, but any local process running as the user can then drive the app.

Consent cannot be a strong boundary: a process with the user's rights can edit the files directly. It is there for awareness and control. Agent edits should be undoable, which matters more for safety.

### D. Long exports

1. **`export` starts a job; `export_status` and `export_cancel` follow it (recommended base).** Works in every client, including those with 60 s to 240 s limits.
2. **One blocking call with progress.** Good in Claude Code, but can time out elsewhere.
3. **Tasks only.** The standard form, but too few clients support it.

Option 1 can later return a Task to clients that declare support.

### E. SDK

`rmcp` is recommended, behind a thin crate of its own so that the core stays free of MCP types. `rust-mcp-sdk` is the fallback.

## Not verified

- No real agent was connected, and `rmcp` was not run inside a GPUI app.
- How Claude Code counts an image towards its 25,000-token limit.
- Whether VS Code passes tool images to the model, and any image limit in Cursor or VS Code.
- Whether Codex's 2048 px resize applies to MCP images, and which of its documented or source timeouts ships in the current release.
- Claude Desktop's limits for local MCPB servers.
- Pages for Unity cover a pre-release package (2.7.0-pre.3).
- The support matrix for extensions is maintained by the community.
- Windows: named pipes were not tried. Access control there works differently from a Unix socket's directory permissions.

## Risks to carry into the map

- **Two protocol eras.** Until clients finish moving to 2026-07-28, test both.
- **The active-document trap.** Tools that act on "the current Diagram" fail in shared use. This affects how #9 and #13 identify a Diagram, including one that has never been saved.
- **Installation.** The relay must sit at a stable path inside a signed app, and clients need their configuration written for them. This belongs to packaging.
- **Headless rendering.** `render_frame` without a window depends on the renderer chosen in #8.
