use leptos::prelude::*;

/// UserDocs — full installation and usage guide for end users running MentisDB locally.
#[component]
pub fn UserDocs() -> impl IntoView {
    view! {
                <section class="docs-page">
                    <div class="container docs-layout">

                        // ── Left sidebar ──────────────────────────────────────────────
                        <aside class="docs-sidebar">
                            <nav class="docs-nav">
                                <a class="docs-nav-link" href="#installation">"Installation"</a>
                                <a class="docs-nav-link" href="#running">"Running the Daemon"</a>
                                <a class="docs-nav-link" href="#configuration">"Configuration"</a>
                                <a class="docs-nav-link" href="#priming">"Priming Your Agent"</a>
                                <a class="docs-nav-link" href="#self-update">"Self-Update"</a>
                                <a class="docs-nav-link" href="#https">"HTTPS & TLS"</a>
                                <a class="docs-nav-link" href="#bearer-token-access">"Bearer Tokens"</a>
                                <a class="docs-nav-link" href="#remote-setup-checklist">"Remote MCP Setup"</a>
                                <a class="docs-nav-link" href="#dashboard">"Web Dashboard"</a>
                                <a class="docs-nav-link" href="#import-memory-md">"Import MEMORY.md"</a>
                                <a class="docs-nav-link" href="#backup-restore">"Backup & Restore"</a>
                                <a class="docs-nav-link" href="#chain-migrations">"Chain Migrations"</a>
                                <a class="docs-nav-link" href="#connecting">"Connecting AI Tools"</a>
                                <a class="docs-nav-link" href="#connecting-automated">"Automated Setup"</a>
                                <a class="docs-nav-link" href="#connecting-manual">"Manual MCP Config"</a>
                                <a class="docs-nav-link" href="#chain-topologies">"Chain Topologies"</a>
                                <a class="docs-nav-link" href="#fleet-coordination">"Fleet Coordination"</a>
                                <a class="docs-nav-link" href="#skills-registry">"The Skills Registry"</a>
                                <a class="docs-nav-link" href="#upgrading-0-13">"Upgrading to 0.13"</a>
                                <a class="docs-nav-link" href="#upgrading-0-12-2">"Upgrading to 0.12.2"</a>
                                <a class="docs-nav-link" href="#upgrading-0-12-1">"Upgrading to 0.12.1"</a>
                                <a class="docs-nav-link" href="#upgrading-0-12">"Upgrading to 0.12"</a>
                                <a class="docs-nav-link" href="#upgrading-0-11">"Upgrading to 0.11"</a>
                                <a class="docs-nav-link" href="#upgrading-0-10-9">"Upgrading to 0.10.9"</a>
                                <a class="docs-nav-link" href="#signatures">"Cryptographic Signatures"</a>
                                <a class="docs-nav-link" href="#public-private-chains">"Public & Private Chains"</a>
                                <a class="docs-nav-link" href="#memory-scopes">"Memory Scopes"</a>
                                <a class="docs-nav-link" href="#temporal-queries">"Temporal Queries"</a>
                                <a class="docs-nav-link" href="#invalidation-dedup">"Invalidation & Dedup"</a>
                                <a class="docs-nav-link" href="#valid-version-retrieval">"Valid-Version Retrieval"</a>
                                <a class="docs-nav-link" href="#ranking-knobs">"Ranking Knobs"</a>
                                <a class="docs-nav-link" href="#standing-context">"Standing Context"</a>
                                <a class="docs-nav-link" href="#cli-subcommands">"CLI Subcommands"</a>
                            </nav>
                        </aside>

                        // ── Main content ──────────────────────────────────────────────
                        <article class="docs-content">

                            // ── Installation ─────────────────────────────────────────
                            <section class="docs-section" id="installation">
                                <h1>"User Guide"</h1>
                                <h2 id="installation">"Installation"</h2>
                                <p>"MentisDB requires Rust. If you don't have it:"</p>
                                <div class="code-block">
                                    <code>"curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"</code>
                                </div>
                                <p>"Then install MentisDB:"</p>
                                <div class="code-block">
                                    <code>"cargo install mentisdb"</code>
                                </div>
                                <p>
                                    "Default features include "
                                    <code>"local-embeddings"</code>
                                    " (FastEmbed MiniLM over ONNX Runtime). The prebuilt Intel macOS \
                                     ("
                                    <code>"x86_64-apple-darwin"</code>
                                    ") release binary is built without it, because ONNX Runtime ships \
                                     no prebuilt library for that target; it uses the built-in "
                                    <code>"local-text-v1"</code>
                                    " vectors instead. Builds with "
                                    <code>"--no-default-features"</code>
                                    " (optionally re-adding "
                                    <code>"--features server"</code>
                                    ") are supported."
                                </p>
                                <h3 id="prebuilt-binaries">"Prebuilt Binaries"</h3>
                                <p>
                                    "Every "
                                    <a href="https://github.com/MentisWare/mentisdb/releases">"GitHub release"</a>
                                    " ships ready-to-run binaries for macOS ("
                                    <code>"mentisdb-macos-arm64"</code>
                                    ", "
                                    <code>"mentisdb-macos-x86_64"</code>
                                    "), Windows ("
                                    <code>"mentisdb-windows-x86_64.exe"</code>
                                    ") and Linux. Since 0.10.10, Linux binaries come in two flavours ("
                                    <a href="https://github.com/MentisWare/mentisdb/issues/21">"#21"</a>
                                    "):"
                                </p>
                                <table class="config-table">
                                    <thead>
                                        <tr>
                                            <th>"Asset"</th>
                                            <th>"Local embeddings"</th>
                                            <th>"Minimum glibc"</th>
                                            <th>"Runs on"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        <tr>
                                            <td><code>"mentisdb-linux-x86_64"</code>", "<code>"mentisdb-linux-arm64"</code></td>
                                            <td>"yes (FastEmbed)"</td>
                                            <td>"2.39"</td>
                                            <td>"Ubuntu 24.04+, Debian 13+, Fedora 40+, RHEL 10, Arch"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"mentisdb-linux-x86_64-compat"</code>", "<code>"mentisdb-linux-arm64-compat"</code></td>
                                            <td>"no"</td>
                                            <td>"2.34"</td>
                                            <td>"Ubuntu 22.04 LTS, Debian 12, RHEL 9, and everything newer"</td>
                                        </tr>
                                    </tbody>
                                </table>
                                <p>
                                    "The full builds need a recent glibc because the prebuilt ONNX Runtime they link \
                                     for local embeddings is itself built against glibc 2.38+. The "
                                    <code>"-compat"</code>
                                    " builds are compiled on Ubuntu 22.04 without the "
                                    <code>"local-embeddings"</code>
                                    " and "
                                    <code>"startup-sound"</code>
                                    " features: lexical search and "
                                    <code>"local-text-v1"</code>
                                    " vectors work as usual, but there is no "
                                    <code>"fastembed-minilm"</code>
                                    " semantic vector provider (the same trade-off as the Intel macOS binary) and no \
                                     startup chime, so they need no ALSA ("
                                    <code>"libasound.so.2"</code>
                                    ") on the host. Release CI fails the build if a "
                                    <code>"-compat"</code>
                                    " binary ever needs a glibc newer than 2.35. Check your glibc with:"
                                </p>
                                <div class="code-block">
                                    <pre><code>{r#"ldd --version | head -1     # e.g. "ldd (Ubuntu GLIBC 2.35-0ubuntu3) 2.35"

# Example: Ubuntu 22.04 on x86_64
curl -fLo mentisdb https://github.com/MentisWare/mentisdb/releases/latest/download/mentisdb-linux-x86_64-compat
chmod +x mentisdb && ./mentisdb --help"#}</code></pre>
                                </div>
                                <p>
                                    "A full binary started on an older glibc fails immediately with "
                                    <code>"version `GLIBC_2.39' not found"</code>
                                    ". If you are on an older distro and want local embeddings, use the "
                                    <a href="#docker">"Docker image"</a>
                                    ": it is self-contained and has full features regardless of the host's glibc. \
                                     (Building from source with "
                                    <code>"--features local-embeddings"</code>
                                    " does not avoid the floor, because the ONNX Runtime library it downloads \
                                     needs glibc 2.38+ too.)"
                                </p>
                                <h3 id="docker">"Docker"</h3>
                                <p>
                                    "Multi-arch ("
                                    <code>"linux/amd64"</code>
                                    ", "
                                    <code>"linux/arm64"</code>
                                    ") images are published to GitHub Container Registry on every \
                                     release (starting with 0.10.10.55), tagged with the release tag ("
                                    <code>"0.10.10.55"</code>
                                    "), the crate version ("
                                    <code>"0.10.10"</code>
                                    ") and "
                                    <code>"latest"</code>
                                    ". It is also the way to get full features, including local embeddings, \
                                     on Linux distros older than glibc 2.39. The image runs "
                                    <code>"mentisdb --headless"</code>
                                    " as a non-root user under "
                                    <code>"tini"</code>
                                    ", so no TTY is needed and "
                                    <code>"docker stop"</code>
                                    " shuts the daemon down cleanly."
                                </p>
                                <div class="code-block">
                                    <pre><code>{r#"docker run -d --name mentisdb \
      -p 127.0.0.1:9471:9471 -p 127.0.0.1:9472:9472 -p 127.0.0.1:9475:9475 \
      -v mentisdb-data:/var/lib/mentisdb \
      ghcr.io/mentisware/mentisdb:latest

    curl http://127.0.0.1:9472/health"#}</code></pre>
                                </div>
                                <ul>
                                    <li>
                                        <code>"/var/lib/mentisdb"</code>
                                        " is "
                                        <code>"MENTISDB_DIR"</code>
                                        ": chains, skills, TLS certificates and the local-embedding model cache ("
                                        <code>".fastembed_cache"</code>
                                        ") persist in the volume. Bind mounts must be writable by uid 991."
                                    </li>
                                    <li>
                                        "Ports: 9471 MCP, 9472 REST, 9475 dashboard (HTTPS). HTTPS MCP/REST (9473/9474) are disabled in the image; enable them with "
                                        <code>"MENTISDB_HTTPS_MCP_PORT"</code>
                                        " / "
                                        <code>"MENTISDB_HTTPS_REST_PORT"</code>
                                        "."
                                    </li>
                                    <li>
                                        "Base image: "
                                        <code>"debian:trixie-slim"</code>
                                        " (glibc 2.41). The image is self-contained, so the host's glibc does not matter."
                                    </li>
                                    <li>
                                        "Any variable from "
                                        <a href="#configuration">"Configuration"</a>
                                        " can be passed with "
                                        <code>"-e"</code>
                                        "."
                                    </li>
                                </ul>
                                <p>
                                    <strong>"Security."</strong>
                                    " The container binds "
                                    <code>"0.0.0.0"</code>
                                    " so published ports work, and a fresh daemon has no authentication. Publish ports on "
                                    <code>"127.0.0.1"</code>
                                    " unless a TLS reverse proxy or VPN is in front, set "
                                    <code>"MENTISDB_BEARER_TOKEN_ACCESS=true"</code>
                                    " (create tokens with "
                                    <code>"docker exec mentisdb mentisdb bearertoken create --global admin"</code>
                                    "), set "
                                    <code>"MENTISDB_DASHBOARD_PIN"</code>
                                    ", and add the hostnames you use to reach the dashboard to "
                                    <code>"MENTISDB_DASHBOARD_ALLOWED_HOSTS"</code>
                                    "."
                                </p>
                            </section>

                            // ── Running the Daemon ───────────────────────────────────
                            <section class="docs-section" id="running">
                                <h2 id="running">"Running the Daemon"</h2>
                                <p>"Start the daemon — it listens on port 9471 by default:"</p>
                                <div class="code-block">
                                    <code>"mentisdb"</code>
                                </div>
                                <p>"To keep it running after closing your terminal:"</p>
                                <div class="code-block">
                                    <code>"nohup mentisdb &"</code>
                                </div>
                                <p>
                                    "The daemon serves both MCP (for AI tools) and REST endpoints \
                                     plus an HTTPS dashboard for human operators."
                                </p>
                                <h3 id="terminal-view">"Terminal View"</h3>
                                <p>
                                    "Started in a terminal, the daemon shows a view with the tabs Chains, Agents, \
                                     Skills and Logs, which follow the running daemon (new in 0.15.0). Chains shows \
                                     the latest public thoughts of the selected chain. The view has no PIN, so of a \
                                     private chain it shows only the name and the number of public thoughts."
                                </p>
                                <ul>
                                    <li>"Left and right switch tabs; up, down, PgUp, PgDn, Home and End move."</li>
                                    <li><code>"Enter"</code>" reads or scrolls a chain's thoughts; "<code>"Tab"</code>" goes to the next panel."</li>
                                    <li><code>"/"</code>" searches the tab, "<code>"s"</code>" sorts, and "<code>"l"</code>" filters the log by level."</li>
                                    <li><code>"c"</code>" or a click copies, and "<code>"a"</code>" copies the agent prompt."</li>
                                    <li><code>"q"</code>" asks before it stops the daemon, and "<code>"Ctrl+C"</code>" stops it. "<code>"Esc"</code>" only closes or clears. "<code>"?"</code>" lists the keys."</li>
                                </ul>
                                <h3 id="headless-mode">"Headless Mode"</h3>
                                <p>
                                    "The daemon auto-promotes to headless HTTP mode whenever \
                                     stdin or stdout is not a TTY. Every common non-interactive \
                                     launch — Docker without "
                                    <code>"-t"</code>
                                    ", "
                                    <code>"nohup mentisdb &"</code>
                                    ", "
                                    <code>"systemd"</code>
                                    " without "
                                    <code>"StandardInput=tty"</code>
                                    ", "
                                    <code>"cron"</code>
                                    ", an SSH session that was disconnected — gets the right \
                                     behavior automatically. The HTTP/MCP/REST servers come up \
                                     and the process idles near 0% CPU."
                                </p>
                                <p>
                                    "To run the headless code path on a machine that does have \
                                     a TTY (for testing, or to suppress the dashboard), pass the \
                                     explicit flag:"
                                </p>
                                <div class="code-block">
                                    <pre><code>{r#"mentisdb --headless               # HTTP/MCP/REST only, no TUI
    mentisdb --mode http --headless   # equivalent; the stdio-proxy form"#}</code></pre>
                                </div>
                                <p>
                                    "Both forms are accepted in either flag order. "
                                    <code>"mentisdb --help"</code>
                                    " lists the flag in the Usage block and gives a full \
                                     description under Flags."
                                </p>
                                <p>"CLI subcommands for quick operations without an MCP client:"</p>
                                <div class="code-block">
                                    <pre><code>{r#"mentisdb add "The sky is blue"
mentisdb search "cache invalidation" --limit 5
mentisdb agents"#}</code></pre>
                                </div>
                            </section>

                            // ── Configuration ────────────────────────────────────────
                            <section class="docs-section" id="configuration">
                                <h2 id="configuration">"Configuration"</h2>
                                <p>"MentisDB is configured via environment variables:"</p>
                                <table class="config-table">
                                    <thead>
                                        <tr>
                                            <th>"Variable"</th>
                                            <th>"Default"</th>
                                            <th>"Description"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        <tr class="config-group-header">
                                            <td colspan="3"><strong>"Storage"</strong></td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_DIR"</code></td>
                                            <td><code>"~/.cloudllm/mentisdb"</code></td>
                                            <td>"Where chain data and TLS files are stored on disk"</td>
                                        </tr>
                                        <tr>
                                            <td>
                                                <code>"MENTISDB_DEFAULT_CHAIN_KEY"</code>
                                                <br/>
                                                <small><em>"(deprecated alias: " <code>"MENTISDB_DEFAULT_KEY"</code> ")"</em></small>
                                            </td>
                                            <td><code>"borganism-brain"</code></td>
                                            <td>
                                                "The chain key used when no "
                                                <code>"chain_key"</code>
                                                " is specified"
                                            </td>
                                        </tr>
        <tr>
                                            <td><code>"MENTISDB_STORAGE_ADAPTER"</code></td>
                                            <td><code>"binary"</code></td>
                                             <td>
                                                 "Storage format for new chains. Only "
                                                 <code>"binary"</code>
                                                 " is accepted; the JSONL adapter can no longer be \
                                                  used to create new chains. Existing JSONL chains \
                                                  remain fully readable and migratable — the adapter \
                                                  is retained for reading and migrating legacy data only"
                                             </td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_GROUP_COMMIT_MS"</code></td>
                                            <td><code>"2"</code></td>
                                            <td>
                                                "Group-commit window in milliseconds for the background \
                                                 binary writer. Appends already queued are batched within \
                                                 this window; a lone append with nothing else queued is \
                                                 flushed immediately. Lower values = lower latency; higher \
                                                 values = better throughput"
                                            </td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_AUTO_FLUSH"</code></td>
                                            <td><code>"true"</code></td>
                                            <td>
                                                "Each append returns after its group commit is written to \
                                                 the chain file. Set to "
                                                <code>"false"</code>
                                                " for higher throughput (less durability)"
                                            </td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_FSYNC"</code></td>
                                            <td><code>"off"</code></td>
                                            <td>
                                                "Set "
                                                <code>"1"</code>
                                                " to fsync after every group commit (power-loss \
                                                 durability, roughly 4x append latency). Explicit flush, \
                                                 shutdown and drop always sync"
                                            </td>
                                        </tr>
                                        <tr class="config-group-header">
                                            <td colspan="3"><strong>"Limits"</strong></td>
                                        </tr>
                                        <tr>
                                            <td><code>"MAX_THOUGHT_PAYLOAD_BYTES"</code></td>
                                            <td><code>"10 MB"</code></td>
                                            <td>
                                                "Maximum size of a single thought payload. Lowered from \
                                                 64 MB as DoS protection. Oversized writes are rejected \
                                                 with an error"
                                            </td>
                                        </tr>
                                        <tr>
                                            <td><code>"MAX_SKILL_SIZE_BYTES"</code></td>
                                            <td><code>"1 MB"</code></td>
                                            <td>
                                                "Upload size limit for a single skill file. Exceeding \
                                                 this limit rejects the upload"
                                            </td>
                                        </tr>
                                        <tr class="config-group-header">
                                            <td colspan="3"><strong>"Networking — HTTP"</strong></td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_BIND_HOST"</code></td>
                                            <td><code>"127.0.0.1"</code></td>
                                            <td>
                                                "IP address the server binds to. Use "
                                                <code>"0.0.0.0"</code>
                                                " for network-wide access (combine with a dashboard PIN)"
                                            </td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_MCP_PORT"</code></td>
                                            <td><code>"9471"</code></td>
                                            <td>"HTTP MCP server port"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_REST_PORT"</code></td>
                                            <td><code>"9472"</code></td>
                                            <td>"HTTP REST API port"</td>
                                        </tr>
                                        <tr class="config-group-header">
                                            <td colspan="3"><strong>"Networking — HTTPS"</strong></td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_HTTPS_MCP_PORT"</code></td>
                                            <td><code>"9473"</code></td>
                                            <td>"HTTPS MCP server port. Set to 0 to disable"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_HTTPS_REST_PORT"</code></td>
                                            <td><code>"9474"</code></td>
                                            <td>"HTTPS REST API port. Set to 0 to disable"</td>
                                        </tr>
                                        <tr class="config-group-header">
                                            <td colspan="3"><strong>"TLS"</strong></td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_TLS_CERT"</code></td>
                                            <td><code>"~/.cloudllm/mentisdb/tls/cert.pem"</code></td>
                                            <td>"Path to the TLS certificate PEM (auto-generated on first start)"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_TLS_KEY"</code></td>
                                            <td><code>"~/.cloudllm/mentisdb/tls/key.pem"</code></td>
                                            <td>"Path to the TLS private key PEM (auto-generated on first start)"</td>
                                        </tr>
                                        <tr class="config-group-header">
                                            <td colspan="3"><strong>"Logging"</strong></td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_VERBOSE"</code></td>
                                            <td><code>"true"</code></td>
                                            <td>"Enable verbose startup and request logging"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_LOG_FILE"</code></td>
                                            <td><em>"unset"</em></td>
                                            <td>"Optional path to write logs to a file"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"RUST_LOG"</code></td>
                                            <td><code>"info"</code></td>
                                            <td>"Log level filter (trace, debug, info, warn, error)"</td>
                                        </tr>
                                        <tr class="config-group-header">
                                            <td colspan="3"><strong>"Audio"</strong></td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_STARTUP_SOUND"</code></td>
                                            <td><code>"true"</code></td>
                                            <td>"Play a 4-note jingle on startup"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_THOUGHT_SOUNDS"</code></td>
                                            <td><code>"false"</code></td>
                                            <td>"Play a unique sound for each ThoughtType on append"</td>
                                        </tr>
                                        <tr class="config-group-header">
                                            <td colspan="3"><strong>"Web Dashboard"</strong></td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_DASHBOARD_PORT"</code></td>
                                            <td><code>"9475"</code></td>
                                            <td>"Dashboard HTTPS port. Set to 0 to disable"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_DASHBOARD_PIN"</code></td>
                                            <td><em>"unset"</em></td>
                                            <td>"Optional PIN to gate dashboard access. Unset = open (localhost only)"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_DASHBOARD_ALLOWED_HOSTS"</code></td>
                                            <td><em>"unset"</em></td>
                                            <td>"Comma-separated extra hostnames/IPs accepted in the Host header (public DNS name or IP, reverse-proxy name). Since 0.11 the dashboard, REST and MCP listeners share this list, and the MCP list is read when the daemon starts. Set via environment, ./.env or <MENTISDB_DIR>/.env; not editable from the dashboard. See "<a href="#dashboard-allowed-hosts">"Host Allowlist"</a></td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_BEARER_TOKEN_ACCESS"</code></td>
                                            <td><code>"false"</code></td>
                                            <td>"Require bearer tokens for MCP requests; use this for remote and multi-user MCP servers"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_MAX_BODY_BYTES"</code></td>
                                            <td><code>"67108864"</code></td>
                                            <td>"Largest body, in bytes, the import routes (/v1/import-markdown, /v1/skills/upload, /v1/extract-memories) accept from an authenticated caller. 64 MiB by default; must be 1048576 to 1073741824, otherwise the daemon refuses to start. Every other route takes at most 2 MiB; larger bodies get 413. A read proof that does not also send X-Mentis-Content-Sha256 is limited to 1 MiB; the CLI and pymentisdb send it"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_MAX_INFLIGHT_BODY_BYTES"</code></td>
                                            <td>"4 x MENTISDB_MAX_BODY_BYTES"</td>
                                            <td>"Body bytes all import requests in flight may hold together; one peer may hold twice the cap and four bodies. Beyond it: 503 with Retry-After. A smaller value is raised to one cap. Other requests use separate fixed pools, so imports never starve them: 64 MiB for authenticated callers (32 MiB per peer) and 16 MiB for anonymous ones (8 MiB per peer)"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_BODY_IDLE_TIMEOUT_SECS"</code></td>
                                            <td><code>"30"</code></td>
                                            <td>"A request body that delivers no data for this long fails with 408; small and anonymous bodies also get a total deadline of twice this, and the minimum rate below applies after a grace period of twice this. Range 1 to 3600; anything else stops the daemon at startup"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_MAX_CONNECTIONS_PER_PEER"</code></td>
                                            <td><code>"256"</code></td>
                                            <td>"Most connections one address may hold open, all listeners together (since 0.13; an IPv6 /64 is one address). 0 turns it off. Loopback is exempt; clients behind one proxy or NAT count as one"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_MIN_BODY_BYTES_PER_SEC"</code></td>
                                            <td><code>"65536"</code></td>
                                            <td>"Slowest rate a request body may sustain, judged in each window of one idle timeout once the grace period (twice the idle timeout) is over; each window counts only its own bytes. A slower body fails with 408. 64 KiB/s by default; 0 switches the rule off (the idle timeout and deadlines still apply). Lower it for imports over a slow link. Range 0 to 1073741824; anything else stops the daemon at startup"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_BEARER_TOKEN"</code></td>
                                            <td><em>"unset"</em></td>
                                            <td>"CLI only: global token that mentisdb backup / restore send to the running daemon's /v1/admin/flush when bearer-token access is on"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_WEBHOOK_ALLOWED_CIDRS"</code></td>
                                            <td><em>"unset"</em></td>
                                            <td>"Comma- or space-separated CIDRs or IPs that webhooks may target despite the private-address block (e.g. 100.64.0.0/10,fd7a:115c:a1e0::/48 for Tailscale). Unset = all internal ranges blocked; an invalid entry or one broader than /8 stops startup. Set via environment, ./.env or <MENTISDB_DIR>/.env. See "<a href="#webhook-allowed-cidrs">"Private webhook targets"</a></td>
                                        </tr>
                                        <tr class="config-group-header">
                                            <td colspan="3"><strong>"Read Proofs (CLI and stdio proxy)"</strong></td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_READ_KEY_FILE"</code></td>
                                            <td><em>"unset"</em></td>
                                            <td>"Ed25519 key file the CLI and the stdio MCP proxy sign every request with, to read private chains (same as --read-key-file). The key never leaves the process"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_READ_AGENT_ID"</code></td>
                                            <td><em>"unset"</em></td>
                                            <td>"Agent id of that key (same as --read-agent)"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_READ_KEY_ID"</code></td>
                                            <td><em>"unset"</em></td>
                                            <td>"Key id of that key (same as --read-key-id)"</td>
                                        </tr>
                                        <tr class="config-group-header">
                                            <td colspan="3"><strong>"Migrations"</strong></td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_MIGRATION_CONCURRENCY"</code></td>
                                            <td><code>"2"</code></td>
                                            <td>"How many chains the background migration manager rewrites at once"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_MIGRATION_BACKUP_RETENTION_DAYS"</code></td>
                                            <td><code>"14"</code></td>
                                            <td>"How long the original of a migrated chain is kept under <MENTISDB_DIR>/migrations/backup/; 0 keeps backups forever"</td>
                                        </tr>
                                        <tr class="config-group-header">
                                            <td colspan="3"><strong>"Daemon Self-Update"</strong></td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_UPDATE_CHECK"</code></td>
                                            <td><code>"true"</code></td>
                                            <td>"Background GitHub release check for mentisdb. Set it to false to disable the startup-time prompt."</td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_UPDATE_REPO"</code></td>
                                            <td><code>"MentisWare/mentisdb"</code></td>
                                            <td>"Optional owner/repo override for the GitHub release source used by the updater."</td>
                                        </tr>
                                        <tr class="config-group-header">
                                            <td colspan="3"><strong>"Deduplication"</strong></td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_DEDUP_THRESHOLD"</code></td>
                                            <td><em>"unset (disabled)"</em></td>
                                            <td>
                                                "Jaccard threshold for auto-dedup on append (0.0–1.0). \
                                                 When set, MentisDB compares new thoughts against recent \
                                                 memories and auto-emits "
                                                <code>"Supersedes"</code>
                                                " so default search hides the older thought. \
                                                 Recommended for multi-agent / long-lived chains: "
                                                <code>"0.85"</code>
                                                ". Without this (or agent-written Supersedes/Corrects/Invalidates), \
                                                 the invalidation set stays empty. See "
                                                <a href="#invalidation-dedup">"Invalidation & Dedup"</a>
                                                "."
                                            </td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_DEDUP_SCAN_WINDOW"</code></td>
                                            <td><code>"64"</code></td>
                                            <td>
                                                "Number of recent thoughts to scan for dedup comparison. \
                                                 Only used when "
                                                <code>"MENTISDB_DEDUP_THRESHOLD"</code>
                                                " is set. Raise on chatty chains (e.g. 128)."
                                            </td>
                                        </tr>
                                        <tr class="config-group-header">
                                            <td colspan="3"><strong>"Search Ranking"</strong></td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_VECTOR_FUSION"</code></td>
                                            <td><code>"relative"</code></td>
                                            <td>"How vector similarity blends with the lexical score: relative (decays with a hit's lexical score relative to the query's best) or absolute (the 0.10 blend). See Ranking Knobs"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_COLLAPSE_DUPLICATES"</code></td>
                                            <td><code>"0.9"</code></td>
                                            <td>"Result-time collapse of near-duplicate hits: a Jaccard threshold in (0, 1], or off. Per request: collapse_duplicates (0 disables)"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_DF_SCOPE"</code></td>
                                            <td><code>"global"</code></td>
                                            <td>"How the lexical stop-word gate counts document frequency: global (any field) or field (per field, experimental)"</td>
                                        </tr>
                                        <tr class="config-group-header">
                                            <td colspan="3"><strong>"Vector Index &amp; Auto-Edges"</strong></td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_EMBEDDINGS"</code></td>
                                            <td><em>"unset (auto)"</em></td>
                                            <td>
                                                "Embeddings mode for managed vector sidecars: "
                                                <code>"off"</code>
                                                ", "
                                                <code>"local-text"</code>
                                                " or "
                                                <code>"fastembed"</code>
                                                ". Unset uses FastEmbed when compiled in"
                                            </td>
                                        </tr>
                                        <tr>
                                            <td><code>"FASTEMBED_CACHE_DIR"</code></td>
                                            <td><code>"<MENTISDB_DIR>/.fastembed_cache"</code></td>
                                            <td>"Where the FastEmbed ONNX model is downloaded and cached"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_HNSW_THRESHOLD"</code></td>
                                            <td><code>"50000"</code></td>
                                            <td>"Minimum number of vectors before the HNSW approximate backend replaces exact cosine search"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_HNSW_EF_CONSTRUCTION"</code></td>
                                            <td><code>"400"</code></td>
                                            <td>"Search width while building the HNSW graph (higher is better recall, slower build)"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_HNSW_EF_SEARCH"</code></td>
                                            <td><code>"128"</code></td>
                                            <td>"Search width for HNSW queries (higher is better recall, slower search)"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_HNSW_BACKGROUND_BUILD"</code></td>
                                            <td><code>"true"</code></td>
                                            <td>"Build HNSW graphs on a background thread"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_AUTO_EDGE_THRESHOLD"</code></td>
                                            <td><code>"0.85"</code></td>
                                            <td>"Similarity threshold for implicit semantic edges used by graph-aware ranked search"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_AUTO_EDGE_K"</code></td>
                                            <td><code>"5"</code></td>
                                            <td>"Maximum implicit neighbours per thought"</td>
                                        </tr>
                                    </tbody>
                                </table>
                            </section>

                            // ── Environment Variables Reference ──────────────────────
                            <section class="docs-section" id="environment-variables">
                                <h2 id="environment-variables">"Environment Variables Reference"</h2>
                                <p>
                                    "Every MentisDB environment variable, grouped by concern. \
                                     Each row lists the default, a one-sentence purpose, and a \
                                     concrete example with a rationale for when you'd reach for \
                                     it. All variables are read once at "
                                    <code>"mentisdb"</code>
                                    " startup unless noted otherwise."
                                </p>

                                <h3>"Storage"</h3>
                                <table class="config-table">
                                    <thead>
                                        <tr>
                                            <th>"Variable"</th>
                                            <th>"Default"</th>
                                            <th>"Purpose"</th>
                                            <th>"Why / example"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        <tr>
                                            <td><code>"MENTISDB_DIR"</code></td>
                                            <td><code>"~/.cloudllm/mentisdb"</code></td>
                                            <td>
                                                "Root directory where chain files, the chain \
                                                 registry, the skill registry, and TLS certs live."
                                            </td>
                                            <td>
                                                <code>"MENTISDB_DIR=/mnt/ssd/mentisdb"</code>
                                                " — point storage at a large fast disk in production."
                                            </td>
                                        </tr>
                                        <tr>
                                            <td>
                                                <code>"MENTISDB_DEFAULT_CHAIN_KEY"</code>
                                                <br/>
                                                <small><em>
                                                    "(deprecated alias: "
                                                    <code>"MENTISDB_DEFAULT_KEY"</code>
                                                    ")"
                                                </em></small>
                                            </td>
                                            <td><code>"borganism-brain"</code></td>
                                            <td>
                                                "Chain used when a request omits "
                                                <code>"chain_key"</code>
                                                "."
                                            </td>
                                            <td>
                                                <code>"MENTISDB_DEFAULT_CHAIN_KEY=team-core"</code>
                                                " — make a shared team chain the implicit default."
                                            </td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_STORAGE_ADAPTER"</code></td>
                                            <td><code>"binary"</code></td>
                                            <td>
                                                "Storage format for new chains; only "
                                                <code>"binary"</code>
                                                " is supported for new chains."
                                            </td>
                                            <td>
                                                <code>"MENTISDB_STORAGE_ADAPTER=binary"</code>
                                                " — set explicitly in ops manifests for future-proofing."
                                            </td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_EMBEDDINGS"</code></td>
                                            <td><em>"unset (auto)"</em></td>
                                            <td>
                                                "Process-wide embeddings mode: "
                                                <code>"off"</code>
                                                " (no vector sidecars, lexical and graph only), "
                                                <code>"local-text"</code>
                                                " (built-in hashing, never loads ONNX) or "
                                                <code>"fastembed"</code>
                                                ". Unset uses FastEmbed when compiled in, local text \
                                                 otherwise. Unknown values are logged and ignored."
                                            </td>
                                            <td>
                                                <code>"MENTISDB_EMBEDDINGS=off"</code>
                                                " — small VPS or container where the ONNX model's \
                                                 memory is not worth it."
                                            </td>
                                        </tr>
                                        <tr>
                                            <td><code>"FASTEMBED_CACHE_DIR"</code></td>
                                            <td><code>"<MENTISDB_DIR>/.fastembed_cache"</code></td>
                                            <td>
                                                "Directory where the FastEmbed ONNX model is \
                                                 downloaded and cached."
                                            </td>
                                            <td>
                                                <code>"FASTEMBED_CACHE_DIR=/var/cache/fastembed"</code>
                                                " — share one model download between hosts or \
                                                 keep it off the data volume."
                                            </td>
                                        </tr>
                                    </tbody>
                                </table>

                                <h3>"Behaviour"</h3>
                                <table class="config-table">
                                    <thead>
                                        <tr>
                                            <th>"Variable"</th>
                                            <th>"Default"</th>
                                            <th>"Purpose"</th>
                                            <th>"Why / example"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        <tr>
                                            <td><code>"MENTISDB_AUTO_FLUSH"</code></td>
                                            <td><code>"true"</code></td>
                                            <td>
                                                <code>"true"</code>
                                                " makes every append wait until its group commit is \
                                                 written to the chain file (crash-safe; add "
                                                <code>"MENTISDB_FSYNC=1"</code>
                                                " for power-loss safety); "
                                                <code>"false"</code>
                                                " batches up to 16 records in a background writer \
                                                 (higher throughput, up to 15 records may be lost \
                                                 on hard crash)."
                                            </td>
                                            <td>
                                                <code>"MENTISDB_AUTO_FLUSH=false"</code>
                                                " — for write-heavy multi-agent hubs where throughput \
                                                 matters more than last-second durability."
                                            </td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_GROUP_COMMIT_MS"</code></td>
                                            <td><code>"2"</code></td>
                                            <td>
                                                "Window in milliseconds for the strict-mode writer \
                                                 to coalesce concurrent appends into one flush. A lone \
                                                 append with nothing else queued flushes immediately."
                                            </td>
                                            <td>
                                                <code>"MENTISDB_GROUP_COMMIT_MS=5"</code>
                                                " — bigger window amortises write and fsync cost under \
                                                 concurrent load at the price of a few ms extra p99 latency."
                                            </td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_FSYNC"</code></td>
                                            <td><em>"unset (off)"</em></td>
                                            <td>
                                                "When "
                                                <code>"1"</code>
                                                " / "
                                                <code>"true"</code>
                                                " / "
                                                <code>"on"</code>
                                                " / "
                                                <code>"yes"</code>
                                                ", fsync the chain file after every group commit. \
                                                 Explicit flush, clean shutdown and dropping a chain \
                                                 always sync regardless."
                                            </td>
                                            <td>
                                                <code>"MENTISDB_FSYNC=1"</code>
                                                " — when losing the last few appends to a power cut is \
                                                 unacceptable. Costs roughly 4x append latency \
                                                 (F_FULLFSYNC on macOS)."
                                            </td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_DEDUP_THRESHOLD"</code></td>
                                            <td><em>"unset (disabled)"</em></td>
                                            <td>
                                                "Jaccard similarity threshold in "
                                                <code>"[0.0, 1.0]"</code>
                                                " for auto-emitting "
                                                <code>"Supersedes"</code>
                                                " relations on near-duplicate appends."
                                            </td>
                                            <td>
                                                <code>"MENTISDB_DEDUP_THRESHOLD=0.85"</code>
                                                " — recommended for production agent memory so \
                                                 near-duplicates get Supersedes edges and stay \
                                                 out of default search."
                                            </td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_DEDUP_SCAN_WINDOW"</code></td>
                                            <td><code>"64"</code></td>
                                            <td>
                                                "How many recent thoughts to scan when dedup is enabled."
                                            </td>
                                            <td>
                                                <code>"MENTISDB_DEDUP_SCAN_WINDOW=128"</code>
                                                " — widen the comparison window on chatty chains \
                                                 where near-duplicates arrive in bursts."
                                            </td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_VERBOSE"</code></td>
                                            <td><code>"true"</code></td>
                                            <td>
                                                "Log each MentisDB operation to the "
                                                <code>"mentisdb::interaction"</code>
                                                " target."
                                            </td>
                                            <td>
                                                <code>"MENTISDB_VERBOSE=false"</code>
                                                " in production where you've attached your own \
                                                 observability and don't need the built-in stream."
                                            </td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_LOG_FILE"</code></td>
                                            <td><em>"unset (stdout only)"</em></td>
                                            <td>
                                                "Optional file path for interaction logs."
                                            </td>
                                            <td>
                                                <code>"MENTISDB_LOG_FILE=/var/log/mentisdb/interactions.log"</code>
                                                " — persist the interaction stream for later audit \
                                                 or log-shipping."
                                            </td>
                                        </tr>
                                    </tbody>
                                </table>

                                <h4>"Durability and crash recovery"</h4>
                                <ul>
                                    <li>
                                        "An append returns once its hash-chained record is durable in the chain file. \
                                         Derived state (search sidecars, overlays, registries) is updated afterwards; a \
                                         failure there is logged and retried or rebuilt on the next append or open \
                                         instead of failing an append that already committed."
                                    </li>
                                    <li>
                                        "If the process or machine died mid-write, opening a binary chain truncates the \
                                         partial final record and saves the dropped bytes beside the chain file as "
                                        <code>"<chain file>.torn-<unix-millis>"</code>
                                        " (mode "
                                        <code>"0600"</code>
                                        "). Only a genuine partial record is truncated: if the bytes after a bad \
                                         length prefix still decode as a complete record, the corruption is \
                                         mid-file, so opening fails with an InvalidData error and the chain file is \
                                         left untouched."
                                    </li>
                                    <li>
                                        "MentisDB assumes one writer process per chain directory; torn-tail repair \
                                         takes no cross-process lock. Never point two daemons, or a daemon and an \
                                         embedded writer, at the same "
                                        <code>"MENTISDB_DIR"</code>
                                        "."
                                    </li>
                                    <li>
                                        "The implicit-edge overlay records how many thoughts it covers and the \
                                         chain head it was built against. After a crash it replays the missing \
                                         tail on open (or rebuilds when the head does not match), so no implicit \
                                         edges are lost."
                                    </li>
                                    <li>
                                        "Chain, agent, webhook and other JSON registries are written to a temporary file \
                                         and renamed into place, so a crash never leaves a half-written registry."
                                    </li>
                                </ul>

                                <h3>"Networking / TLS"</h3>
                                <table class="config-table">
                                    <thead>
                                        <tr>
                                            <th>"Variable"</th>
                                            <th>"Default"</th>
                                            <th>"Purpose"</th>
                                            <th>"Why / example"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        <tr>
                                            <td><code>"MENTISDB_BIND_HOST"</code></td>
                                            <td><code>"127.0.0.1"</code></td>
                                            <td>
                                                "IP address for all server sockets."
                                            </td>
                                            <td>
                                                <code>"MENTISDB_BIND_HOST=0.0.0.0"</code>
                                                " — bind to all interfaces (use with care; firewall \
                                                 or set a dashboard PIN first)."
                                            </td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_MCP_PORT"</code></td>
                                            <td><code>"9471"</code></td>
                                            <td>"HTTP MCP server port."</td>
                                            <td>
                                                <code>"MENTISDB_MCP_PORT=19471"</code>
                                                " — move off the default when running a second \
                                                 daemon on the same host."
                                            </td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_REST_PORT"</code></td>
                                            <td><code>"9472"</code></td>
                                            <td>"HTTP REST server port."</td>
                                            <td>
                                                <code>"MENTISDB_REST_PORT=19472"</code>
                                                " — align with the MCP port offset when running a \
                                                 side-by-side instance."
                                            </td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_HTTPS_MCP_PORT"</code></td>
                                            <td><code>"9473"</code></td>
                                            <td>
                                                "HTTPS MCP port; set to "
                                                <code>"0"</code>
                                                " to disable."
                                            </td>
                                            <td>
                                                <code>"MENTISDB_HTTPS_MCP_PORT=0"</code>
                                                " — turn off HTTPS MCP entirely on a fully-internal host."
                                            </td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_HTTPS_REST_PORT"</code></td>
                                            <td><code>"9474"</code></td>
                                            <td>
                                                "HTTPS REST port; set to "
                                                <code>"0"</code>
                                                " to disable."
                                            </td>
                                            <td>
                                                <code>"MENTISDB_HTTPS_REST_PORT=0"</code>
                                                " — disable HTTPS REST when terminating TLS at a reverse proxy."
                                            </td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_TLS_CERT"</code></td>
                                            <td><code>"<MENTISDB_DIR>/tls/cert.pem"</code></td>
                                            <td>
                                                "PEM cert path. Auto-generated on first boot if absent."
                                            </td>
                                            <td>
                                                <code>"MENTISDB_TLS_CERT=/etc/ssl/mentisdb/fullchain.pem"</code>
                                                " — swap in a CA-signed cert instead of the default self-signed one."
                                            </td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_TLS_KEY"</code></td>
                                            <td><code>"<MENTISDB_DIR>/tls/key.pem"</code></td>
                                            <td>"PEM key path."</td>
                                            <td>
                                                <code>"MENTISDB_TLS_KEY=/etc/ssl/mentisdb/privkey.pem"</code>
                                                " — pair with a CA-signed cert from a secrets mount."
                                            </td>
                                        </tr>
                                    </tbody>
                                </table>

                                <h3>"Dashboard"</h3>
                                <table class="config-table">
                                    <thead>
                                        <tr>
                                            <th>"Variable"</th>
                                            <th>"Default"</th>
                                            <th>"Purpose"</th>
                                            <th>"Why / example"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        <tr>
                                            <td><code>"MENTISDB_DASHBOARD_PORT"</code></td>
                                            <td><code>"9475"</code></td>
                                            <td>
                                                "HTTPS-only dashboard port; set to "
                                                <code>"0"</code>
                                                " to disable entirely."
                                            </td>
                                            <td>
                                                <code>"MENTISDB_DASHBOARD_PORT=0"</code>
                                                " — turn the dashboard off on headless servers where \
                                                 only the MCP/REST APIs are needed."
                                            </td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_DASHBOARD_PIN"</code></td>
                                            <td><em>"unset"</em></td>
                                            <td>
                                                "Shared PIN required to access the dashboard; empty \
                                                 string is treated as absent."
                                            </td>
                                            <td>
                                                <code>"MENTISDB_DASHBOARD_PIN=8472-9471"</code>
                                                " — required whenever you bind the dashboard off "
                                                <code>"127.0.0.1"</code>
                                                "."
                                            </td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_BEARER_TOKEN_ACCESS"</code></td>
                                            <td><code>"false"</code></td>
                                            <td>
                                                "When true, MCP requests must include an active bearer \
                                                 token. Tokens can be global or limited to one or more chains."
                                            </td>
                                            <td>
                                                <code>"MENTISDB_BEARER_TOKEN_ACCESS=true"</code>
                                                " — turn this on before exposing MCP to remote users."
                                            </td>
                                        </tr>
                                    </tbody>
                                </table>

                                <h3>"Updates"</h3>
                                <table class="config-table">
                                    <thead>
                                        <tr>
                                            <th>"Variable"</th>
                                            <th>"Default"</th>
                                            <th>"Purpose"</th>
                                            <th>"Why / example"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        <tr>
                                            <td><code>"MENTISDB_UPDATE_CHECK"</code></td>
                                            <td><code>"true"</code></td>
                                            <td>
                                                "Enable/disable the automatic update check on daemon startup."
                                            </td>
                                            <td>
                                                <code>"MENTISDB_UPDATE_CHECK=false"</code>
                                                " in CI — keeps test runs deterministic and offline."
                                            </td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_UPDATE_REPO"</code></td>
                                            <td><code>"MentisWare/mentisdb"</code></td>
                                            <td>
                                                "Override the GitHub repo the updater polls (useful for forks)."
                                            </td>
                                            <td>
                                                <code>"MENTISDB_UPDATE_REPO=my-org/mentisdb-fork"</code>
                                                " — track an internal fork's release channel instead of upstream."
                                            </td>
                                        </tr>
                                    </tbody>
                                </table>

                                <h3>"Audio"</h3>
                                <table class="config-table">
                                    <thead>
                                        <tr>
                                            <th>"Variable"</th>
                                            <th>"Default"</th>
                                            <th>"Purpose"</th>
                                            <th>"Why / example"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        <tr>
                                            <td><code>"MENTISDB_STARTUP_SOUND"</code></td>
                                            <td><code>"true"</code></td>
                                            <td>
                                                "On by default in builds with the "
                                                <code>"startup-sound"</code>
                                                " feature: the daemon plays a short chime at startup. Set to "
                                                <code>"0"</code>
                                                ", "
                                                <code>"false"</code>
                                                ", "
                                                <code>"no"</code>
                                                " or "
                                                <code>"off"</code>
                                                " to silence it."
                                            </td>
                                            <td>
                                                <code>"MENTISDB_STARTUP_SOUND=false"</code>
                                                " on a shared machine or a headless server."
                                            </td>
                                        </tr>
                                        <tr>
                                            <td><code>"MENTISDB_THOUGHT_SOUNDS"</code></td>
                                            <td><em>"unset (off)"</em></td>
                                            <td>
                                                "Set to "
                                                <code>"1"</code>
                                                "/"
                                                <code>"true"</code>
                                                " to play a per-thought-type sound on each append."
                                            </td>
                                            <td>
                                                <code>"MENTISDB_THOUGHT_SOUNDS=true"</code>
                                                " — audible feedback while pair-programming with an \
                                                 agent; leave off on shared machines."
                                            </td>
                                        </tr>
                                    </tbody>
                                </table>
                            </section>

                            // ── Priming Your Agent ───────────────────────────────────
                            <section class="docs-section" id="priming">
                                <h2 id="priming">"Priming Your Agent"</h2>
                                <p>
                                    "Priming an agent for MentisDB is one sentence. Just type:"
                                </p>
                                <div class="code-block">
                                    <pre><code>"use mentisdb as your memory system"</code></pre>
                                </div>
                                <p>
                                    "That is all. The agent handles the rest automatically:"
                                </p>
                                <ol>
                                    <li>
                                        <strong>"Detect and select chain"</strong>
                                        " — calls "
                                        <code>"mentisdb_list_chains"</code>
                                        " to see what chains exist, then picks the one whose name best matches \
                                         the current project, repository, or working folder. If no chains exist \
                                         yet, it asks you to name a new one before proceeding."
                                    </li>
                                    <li>
                                        <strong>"Bootstrap"</strong>
                                        " — calls "
                                        <code>"mentisdb_bootstrap"</code>
                                        " with the chosen chain key to create or reopen that chain, then \
                                         calls "
                                        <code>"mentisdb_list_agents"</code>
                                        " and reuses the existing specialist that best matches the current \
                                         task, followed by "
                                        <code>"mentisdb_standing_context"</code>
                                        " (durable preferences, constraints and decisions of any age) and "
                                        <code>"mentisdb_recent_context"</code>
                                        " (where things left off) to reload prior state."
                                    </li>
                                    <li>
                                        <strong>"Load skill rules"</strong>
                                        " — reads "
                                        <code>"mentisdb://skill/core"</code>
                                        " so it knows exactly how to write thoughts, search, and manage context"
                                    </li>
                                    <li>
                                        <strong>"Self-seed"</strong>
                                        " — writes a Summary checkpoint so every future session recovers state \
                                         automatically without needing to re-prime"
                                    </li>
                                </ol>
                                <div class="docs-callout-tip">
                                    <p>
                                        <strong>"First time?"</strong>
                                        " If no memory chains exist yet, the agent will briefly explain what a \
                                         chain is and ask what to name it — usually your project or repository \
                                         name works well."
                                    </p>
                                </div>
                                <div class="docs-callout-tip">
                                    <p>
                                        <strong>"Tip:"</strong>
                                        " Add this phrase to your tool's system-prompt or project instructions \
                                         file and every new agent session will prime itself automatically — \
                                         you will never need to type it again."
                                    </p>
                                </div>

                                <h3>"Additional tips"</h3>
                                <ul>
                                    <li>
                                        "Give the agent a stable "
                                        <code>"agent_id"</code>
                                        " — this is how its memories are attributed and retrieved later"
                                    </li>
                                    <li>
                                        "Tell it which "
                                        <code>"chain_key"</code>
                                        " to use if you run multiple chains (e.g. one per project)"
                                    </li>
                                    <li>
                                        "Instruct it to load memories "
                                        <em>"before starting"</em>
                                        " — not after it has already made decisions"
                                    </li>
                                    <li>
                                        "If your client supports MCP resources, tell the agent to read "
                                        <code>"mentisdb://skill/core"</code>
                                        " first; only use "
                                        <code>"GET /mentisdb_skill_md"</code>
                                        " as a fallback for non-MCP or limited clients"
                                    </li>
                                    <li>
                                        "If you do not specify a chain up front, tell the agent to prefer \
                                         a chain whose name matches the current repo or working folder"
                                    </li>
                                    <li>
                                        "Ask it to write a "
                                        <code>"Summary"</code>
                                        " checkpoint before compacting its context or ending a long session"
                                    </li>
                                </ul>
                            </section>

                            // ── Self-Update ────────────────────────────────────────
                            <section class="docs-section" id="self-update">
                                <h2 id="self-update">"Self-Update"</h2>
                                <p>
                                    "MentisDB's daemon checks GitHub for a newer release after startup \
                                     by default. On an interactive terminal, the daemon finishes \
                                     booting, then shows an ASCII prompt asking whether it should \
                                     update itself with "
                                    <code>"cargo install"</code>
                                    "."
                                </p>
                                <div class="code-block">
                                    <code>"MENTISDB_UPDATE_CHECK=0 mentisdb"</code>
                                </div>
                                <p>
                                    "Version comparison uses the first three numeric components only. \
                                     That means a release tag like "
                                    <code>"0.6.1.14"</code>
                                    " is treated as core version "
                                    <code>"0.6.1"</code>
                                    ", and the fourth number is only the monotonically increasing \
                                     release counter."
                                </p>
                                <p>
                                    "If the terminal is non-interactive, MentisDB never blocks on stdin. \
                                     It prints the exact "
                                    <code>"cargo install --git ... --tag ..."</code>
                                    " command you can run manually instead."
                                </p>
                                <p>
                                    "Use "
                                    <code>"MENTISDB_UPDATE_CHECK=0"</code>
                                    " when you want a quiet daemon with no release prompt."
                                </p>
                            </section>

                            // ── HTTPS & TLS ──────────────────────────────────────────
                            <section class="docs-section" id="https">
                                <h2 id="https">"HTTPS & TLS"</h2>
                                <p>
                                    "MentisDB automatically generates a self-signed TLS certificate on \
                                     first startup using "
                                    <code>"rcgen"</code>
                                    ". This enables encrypted connections on two dedicated HTTPS ports \
                                     alongside the plain HTTP ports. No manual certificate management \
                                     is required."
                                </p>

                                <h3>"Port Map"</h3>
                                <table class="config-table">
                                    <thead>
                                        <tr>
                                            <th>"Port"</th>
                                            <th>"Protocol"</th>
                                            <th>"Purpose"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        <tr>
                                            <td><code>"9471"</code></td>
                                            <td>"HTTP"</td>
                                            <td>"MCP server"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"9472"</code></td>
                                            <td>"HTTP"</td>
                                            <td>"REST API"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"9473"</code></td>
                                            <td>"HTTPS"</td>
                                            <td>"MCP server (TLS)"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"9474"</code></td>
                                            <td>"HTTPS"</td>
                                            <td>"REST API (TLS)"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"9475"</code></td>
                                            <td>"HTTPS"</td>
                                            <td>"Web Dashboard"</td>
                                        </tr>
                                    </tbody>
                                </table>

                                <h3>"The my.mentisdb.com Hostname"</h3>
                                <p>
                                    <code>"my.mentisdb.com"</code>
                                    " is a public DNS A-record that resolves to "
                                    <code>"127.0.0.1"</code>
                                    ". The auto-generated certificate includes it as a Subject \
                                     Alternative Name alongside "
                                    <code>"localhost"</code>
                                    " and "
                                    <code>"127.0.0.1"</code>
                                    ". Once you trust the certificate on your machine, you can use \
                                     "
                                    <code>"https://my.mentisdb.com:9473"</code>
                                    " as a friendly, stable hostname in MCP configs — no port-forwarding \
                                     or extra DNS setup required."
                                </p>
                                <p>
                                    "Since 0.11 the daemon accepts "
                                    <code>"my.mentisdb.com"</code>
                                    " only on its TLS listeners (HTTPS MCP 9473, HTTPS REST 9474, dashboard \
                                     9475). It is a public DNS name MentisDB does not control, so the plain \
                                     HTTP ports 9471 and 9472 answer 403 to it unless you list it in "
                                    <code>"MENTISDB_DASHBOARD_ALLOWED_HOSTS"</code>
                                    ". Use the "
                                    <code>"https://"</code>
                                    " URL, or "
                                    <code>"http://localhost:9471"</code>
                                    " for plain HTTP."
                                </p>

                                <h3>"Trusting the Self-Signed Certificate"</h3>
                                <p>
                                    "The certificate is saved to "
                                    <code>"~/.cloudllm/mentisdb/tls/cert.pem"</code>
                                    " on first startup. Run the appropriate command once per machine:"
                                </p>

                                <h4>"macOS"</h4>
                                <div class="code-block">
                                    <pre><code>{r#"sudo security add-trusted-cert -d -r trustRoot \
            -k /Library/Keychains/System.keychain \
            ~/.cloudllm/mentisdb/tls/cert.pem"#}</code></pre>
                                </div>

                                <h4>"Linux"</h4>
                                <div class="code-block">
                                    <pre><code>{r#"sudo cp ~/.cloudllm/mentisdb/tls/cert.pem \
    /usr/local/share/ca-certificates/mentisdb.crt
sudo update-ca-certificates"#}</code></pre>
                                </div>

                                <h4>"Windows"</h4>
                                <p>
                                    "Double-click "
                                    <code>"cert.pem"</code>
                                    " → "
                                    <em>"Install Certificate"</em>
                                    " → Local Machine → Trusted Root Certification Authorities → Finish."
                                </p>

                                <div class="docs-callout docs-callout-tip">
                                    "After trusting the certificate, restart your MCP client (e.g. Claude \
                                     Desktop) and use "
                                    <code>"https://my.mentisdb.com:9473"</code>
                                    " as the server URL."
                                </div>

                                <h3>"Certificate Lifetime"</h3>
                                <p>
                                    "A generated certificate is valid from one day before it was made to two \
                                     years after. Since 0.11 the daemon checks the certificate it is about to \
                                     serve at startup: an expired certificate that MentisDB generated is \
                                     regenerated with the same names and a new key pair (clients must trust \
                                     the new one), a certificate expiring within 30 days logs a warning naming "
                                    <code>"mentisdb cert --force"</code>
                                    ", and an expired certificate you supplied yourself is only warned about."
                                </p>

                                <h3>"Minting a Custom Certificate"</h3>
                                <p>
                                    "When the auto-generated SAN set is not enough — for example you are \
                                     running the daemon on a VPS with a public IP, or you need the cert \
                                     to be valid for a custom hostname your team uses — use the "
                                    <code>"mentisdb cert"</code>
                                    " subcommand to mint a fresh self-signed certificate with an \
                                     extra Subject Alternative Name (SAN) of your choice. The command \
                                     also writes the new paths into your local "
                                    <code>".env"</code>
                                    " so the next daemon start picks the new cert up automatically."
                                </p>

                                <h4>"What gets included in the SAN set"</h4>
                                <ul>
                                    <li>
                                        <code>"my.mentisdb.com"</code>
                                        " (DNS) and "
                                        <code>"localhost"</code>
                                        " (DNS) — always present so the daemon is reachable by the \
                                         friendly local hostname."
                                    </li>
                                    <li>
                                        <code>"127.0.0.1"</code>
                                        " and every unicast IPv6 / IPv4 address on every active host \
                                         interface — the cert is valid for any IP the box exposes."
                                    </li>
                                    <li>
                                        <code>"MENTISDB_BIND_HOST"</code>
                                        " when it is a DNS name — useful for "
                                        <code>"vps.example.com"</code>
                                        "-style deployments."
                                    </li>
                                    <li>
                                        "Your "
                                        <code>"<ip-or-domain>"</code>
                                        " argument, when supplied — IP literals are added as "
                                        <code>"IPAddress"</code>
                                        " SANs, everything else as "
                                        <code>"DnsName"</code>
                                        " SANs."
                                    </li>
                                </ul>

                                <h4>"Usage"</h4>
                                <pre><code>{r#"# 1. Standard cert into the default location (writes to
#    ~/.cloudllm/mentisdb/tls/ and updates ./.env)
mentisdb cert

# 2. Add a public VPS IP as a SAN so the cert is valid for that IP
mentisdb cert 192.0.2.10

# 3. Add a custom DNS hostname
mentisdb cert vps.example.com

# 4. Regenerate an existing cert (e.g. after adding a new IP to the box)
mentisdb cert 192.0.2.10 --force

# 5. Reset to factory defaults: delete existing cert/key, then generate fresh
mentisdb cert --reset

# 6. Write to a non-default directory and update a custom .env file
mentisdb cert 192.0.2.10 \
    --out-dir /etc/mentisdb/tls \
    --env-file /etc/mentisdb/mentisdb.env

# 7. Print the values without touching any .env (for ephemeral hosts)
mentisdb cert --no-env-update"#}</code></pre>

                                <h4>"Options"</h4>
                                <table class="config-table">
                                    <thead>
                                        <tr>
                                            <th>"Argument / Flag"</th>
                                            <th>"Description"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        <tr>
                                            <td><code>"&lt;ip-or-domain&gt;"</code></td>
                                            <td>
                                                "Optional IP literal or DNS hostname to add as an extra \
                                                 SAN. IPv4 and IPv6 literals become IP SANs; anything \
                                                 else becomes a DNS SAN. Omit to mint a cert with only the \
                                                 standard SAN set."
                                            </td>
                                        </tr>
                                         <tr>
                                             <td><code>"--force"</code></td>
                                             <td>
                                                 "Overwrite an existing "
                                                 <code>"cert.pem"</code>
                                                 " / "
                                                 <code>"key.pem"</code>
                                                 " on disk. Without this flag the command refuses to \
                                                  clobber a pre-existing cert so operators do not \
                                                  accidentally invalidate an already-trusted one."
                                             </td>
                                         </tr>
                                         <tr>
                                             <td><code>"--reset"</code></td>
                                             <td>
                                                 "Delete any existing "
                                                 <code>"cert.pem"</code>
                                                 " / "
                                                 <code>"key.pem"</code>
                                                 " files first, then generate a fresh factory-default \
                                                  certificate",
                                             </td>
                                         </tr>
                                        <tr>
                                            <td><code>"--out-dir &lt;path&gt;"</code></td>
                                            <td>
                                                "Directory to write "
                                                <code>"cert.pem"</code>
                                                " and "
                                                <code>"key.pem"</code>
                                                " into. Defaults to the directory of "
                                                <code>"MENTISDB_TLS_CERT"</code>
                                                " (or the platform default "
                                                <code>"~/.cloudllm/mentisdb/tls/"</code>
                                                ")."
                                            </td>
                                        </tr>
                                        <tr>
                                            <td><code>"--env-file &lt;path&gt;"</code></td>
                                            <td>
                                                "Path to the "
                                                <code>".env"</code>
                                                " file to update with the new cert paths. Defaults to "
                                                <code>"./.env"</code>
                                                "."
                                            </td>
                                        </tr>
                                        <tr>
                                            <td><code>"--no-env-update"</code></td>
                                            <td>
                                                "Skip updating the "
                                                <code>".env"</code>
                                                " file. The cert is still minted, the SAN list and SHA-256 \
                                                 fingerprint are still printed, and the command prints the \
                                                 "
                                                <code>"export MENTISDB_TLS_CERT=..."</code>
                                                " lines for you to paste into a shell rc."
                                            </td>
                                        </tr>
                                    </tbody>
                                </table>

                                <h4>"When the new cert takes effect"</h4>
                                <p>
                                    "The new "
                                    <code>"cert.pem"</code>
                                    " and "
                                    <code>"key.pem"</code>
                                    " are written immediately and "
                                    <code>"MENTISDB_TLS_CERT"</code>
                                    " / "
                                    <code>"MENTISDB_TLS_KEY"</code>
                                    " are updated on disk. The running daemon keeps using the cert it \
                                     loaded at startup, so "
                                    <strong>"restart the daemon"</strong>
                                    " ("
                                    <code>"Ctrl-C"</code>
                                    " in the TUI or stop the background process) for the new cert to be \
                                     served on the next HTTPS request. Subsequent calls to "
                                    <code>"mentisdb cert"</code>
                                    " without "
                                    <code>"--force"</code>
                                    " reuse the existing cert so the in-flight HTTPS fingerprint stays \
                                     stable across restarts."
                                </p>

                                <div class="docs-callout docs-callout-tip">
                                    "Cross-check the new cert from any machine with "
                                    <code>"openssl s_client -connect &lt;host&gt;:9473 -showcerts &lt;/dev/null 2&gt;/dev/null | openssl x509 -fingerprint -sha256 -noout"</code>
                                    " and compare against the "
                                    <code>"SHA-256 fingerprint:"</code>
                                    " line that "
                                    <code>"mentisdb cert"</code>
                                    " prints. If they match, the running daemon is serving the cert you \
                                     just minted."
                                </div>

                                <h3>"Disabling HTTPS"</h3>
                                <p>"Set both HTTPS ports to 0 to run HTTP-only:"</p>
                                <div class="code-block">
                                    <pre><code>{r#"MENTISDB_HTTPS_MCP_PORT=0
            MENTISDB_HTTPS_REST_PORT=0"#}</code></pre>
                                </div>
                            </section>

                            // ── Bearer Token Access ─────────────────────────────────
                            <section class="docs-section" id="bearer-token-access">
                                <h2 id="bearer-token-access">"Bearer Token MCP Access"</h2>
                                <p>
                                    "Bearer-token access protects the MCP surface when a MentisDB \
                                     server runs on a remote host or serves multiple users. It is off \
                                     by default for local development. Turn it on with:"
                                </p>
                                <div class="code-block">
                                    <pre><code>{r#"MENTISDB_BIND_HOST=0.0.0.0
MENTISDB_BEARER_TOKEN_ACCESS=true
MENTISDB_DASHBOARD_PIN=change-me
mentisdb"#}</code></pre>
                                </div>
                                <p>
                                    "The switch can also be toggled live from the dashboard Settings \
                                     screen without restarting the daemon. Token records are stored in \
                                     the MentisDB directory as hashes and metadata; raw tokens are \
                                     printed once and are never persisted."
                                </p>

                                <h3>"Token Scopes"</h3>
                                <table class="config-table">
                                    <thead>
                                        <tr>
                                            <th>"Scope"</th>
                                            <th>"Create command"</th>
                                            <th>"What it can access"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        <tr>
                                            <td><code>"global"</code></td>
                                            <td><code>"mentisdb bearertoken create --global admin-laptop"</code></td>
                                            <td>"Every chain and every server-wide operation: chain listing, migration control, webhook list/delete, publishing or changing global skills, listing every chain's skills ("<code>"all_chains"</code>"), and "<code>"/v1/admin/flush"</code>"."</td>
                                        </tr>
                                        <tr>
                                            <td><code>"chain:<key>"</code>" or "<code>"chains:<key>,<key>"</code></td>
                                            <td><code>"mentisdb bearertoken create team-agent --chain alice --chain shared"</code></td>
                                            <td>"Only REST and MCP calls that operate on one of those chains, including publishing and managing skills private to those chains (see "<a href="#chain-scoped-skills">"Chain-scoped skills"</a>"). Server-wide operations require a global token."</td>
                                        </tr>
                                        <tr>
                                            <td><code>"chain:<key>;read:<key>"</code></td>
                                            <td><code>"mentisdb bearertoken create project-agent --read shared-rules --chain project-a"</code></td>
                                            <td>"Since 0.14.0: reads and searches the "<code>"--read"</code>" chains, reads and writes the "<code>"--chain"</code>" ones. Any change to a read-only chain is refused with an error that names it (403 over REST, a tool error over MCP), and so is superseding, correcting or invalidating one of its thoughts from another chain. Other links to its thoughts are allowed."</td>
                                        </tr>
                                    </tbody>
                                </table>
                                <p>
                                    "REST and MCP share one authorization table. With a chain-scoped token: "
                                </p>
                                <ul>
                                    <li>
                                        <code>"GET /v1/chains"</code>
                                        " / "
                                        <code>"mentisdb_list_chains"</code>
                                        ", "
                                        <code>"GET /v1/webhooks"</code>
                                        ", "
                                        <code>"DELETE /v1/webhooks/{id}"</code>
                                        ", migration control and "
                                        <code>"POST /v1/admin/flush"</code>
                                        " are rejected (global-only), and so is publishing, deprecating, revoking or \
                                         deleting a "<em>"global"</em>" skill (403)."
                                    </li>
                                    <li>
                                        "Webhook registration is allowed only with a "
                                        <code>"chain_key_filter"</code>
                                        " inside the token's scope."
                                    </li>
                                    <li>
                                        <code>"POST /v1/agents"</code>
                                        " and the other agent-registry routes are checked against the requested "
                                        <code>"chain_key"</code>
                                        "; a single-chain token that omits it gets its own chain."
                                    </li>
                                    <li>"Out-of-scope calls return 401."</li>
                                </ul>
                                <p>
                                    "A token's "
                                    <code>"last_used_at"</code>
                                    " is tracked in memory on every request but written to disk at most once a \
                                     minute, so "
                                    <code>"mentisdb bearertoken list"</code>
                                    " can lag by up to 60 seconds. Request bodies are limited to "
                                    "2 MiB on ordinary routes, and up to "
                                    <code>"MENTISDB_MAX_BODY_BYTES"</code>
                                    " (64 MiB by default) on the import routes for a caller with a valid token; larger ones are rejected with 413."
                                </p>

                                <h3>"Managing Tokens"</h3>
                                <div class="code-block">
                                    <pre><code>{r#"mentisdb bearertoken
mentisdb bearertoken create --global admin-laptop
mentisdb bearertoken create --chain alice alice-agent
mentisdb bearertoken create bob-agent --chain bob
mentisdb bearertoken create team-agent --chain alice --chain shared
mentisdb bearertoken create project-agent --read shared-rules --chain project-a
mentisdb bearertoken list
mentisdb bearertoken list --chain alice
mentisdb bearertoken list --chain alice --chain shared
mentisdb bearertoken remove alice-agent"#}</code></pre>
                                </div>
                                <p>
                                    "The dashboard Settings screen exposes the same create, list, and \
                                     revoke operations with an alias field, a Global/Chains selector, \
                                     a multi-chain picker, and a token table. Keep global tokens for \
                                     trusted administrators; issue chain tokens to users or agents that \
                                     should only work in a bounded set of memory chains."
                                </p>

                                <h3>"Harness Configuration Examples"</h3>
                                <p>
                                    "Every remote harness must send the same HTTP header:"
                                </p>
                                <div class="code-block">
                                    <pre><code>"Authorization: Bearer mentisdb_replace_me"</code></pre>
                                </div>

                                <h4>"Codex"</h4>
                                <p>"Edit " <code>"~/.codex/config.toml"</code> ":"</p>
                                <div class="code-block">
                                    <pre><code>{r#"[mcp_servers.mentisdb]
url = "https://my.mentisdb.com:9473"
headers = { Authorization = "Bearer mentisdb_replace_me" }"#}</code></pre>
                                </div>

                                <h4>"Claude Code"</h4>
                                <div class="code-block">
                                    <pre><code>{r#"claude mcp add-json mentisdb \
    '{"type":"http","url":"https://my.mentisdb.com:9473","headers":{"Authorization":"Bearer mentisdb_replace_me"}}' \
    --scope user"#}</code></pre>
                                </div>

                                <h4>"Qwen Code"</h4>
                                <div class="code-block">
                                    <pre><code>{r#"qwen mcp add --scope user --transport http mentisdb https://my.mentisdb.com:9473 \
    --header "Authorization: Bearer mentisdb_replace_me""#}</code></pre>
                                </div>
                                <p>"Or edit " <code>"~/.qwen/settings.json"</code> ":"</p>
                                <div class="code-block">
                                    <pre><code>{r#"{
  "mcpServers": {
    "mentisdb": {
      "httpUrl": "https://my.mentisdb.com:9473",
      "headers": {
        "Authorization": "Bearer mentisdb_replace_me"
      }
    }
  }
}"#}</code></pre>
                                </div>

                                <h4>"GitHub Copilot CLI"</h4>
                                <p>"Edit " <code>"~/.copilot/mcp-config.json"</code> ":"</p>
                                <div class="code-block">
                                    <pre><code>{r#"{
  "mcpServers": {
    "mentisdb": {
      "type": "http",
      "url": "https://my.mentisdb.com:9473",
      "headers": {
        "Authorization": "Bearer mentisdb_replace_me"
      },
      "tools": ["*"]
    }
  }
}"#}</code></pre>
                                </div>

                                <h4>"VS Code + Copilot"</h4>
                                <p>"Edit " <code>".vscode/mcp.json"</code> " or your user " <code>"mcp.json"</code> ":"</p>
                                <div class="code-block">
                                    <pre><code>{r#"{
  "servers": {
    "mentisdb": {
      "type": "http",
      "url": "https://my.mentisdb.com:9473",
      "headers": {
        "Authorization": "Bearer mentisdb_replace_me"
      }
    }
  }
}"#}</code></pre>
                                </div>

                                <h4>"OpenCode"</h4>
                                <p>"Edit " <code>"~/.config/opencode/opencode.json"</code> ":"</p>
                                <div class="code-block">
                                    <pre><code>{r#"{
  "mcp": {
    "mentisdb": {
      "type": "remote",
      "url": "https://my.mentisdb.com:9473",
      "enabled": true,
      "oauth": false,
      "headers": {
        "Authorization": "Bearer mentisdb_replace_me"
      }
    }
  }
}"#}</code></pre>
                                </div>

                                <h4>"Hermes Agent"</h4>
                                <p>"Edit " <code>"~/.hermes/config.yaml"</code> ":"</p>
                                <div class="code-block">
                                    <pre><code>{r#"mcp_servers:
  mentisdb:
    url: "https://my.mentisdb.com:9473"
    headers:
      Authorization: "Bearer mentisdb_replace_me""#}</code></pre>
                                </div>

                                <h3 id="remote-setup-checklist">"Remote Setup Checklist"</h3>
                                <p>
                                    "Most remote-connection problems are not MentisDB problems: the \
                                     client is talking to the wrong address, a leftover local entry \
                                     wins over the remote one, or the token never reaches the server. \
                                     Work through these steps in order."
                                </p>

                                <h4>"1. Test the endpoint before configuring any client"</h4>
                                <p>
                                    "Replace the host and token with yours. The first call needs no \
                                     token; the second proves the token works (it lists the MCP tools)."
                                </p>
                                <div class="code-block">
                                    <pre><code>{r#"curl -s https://my.mentisdb.com:9473/health

curl -s -X POST https://my.mentisdb.com:9473/ \
  -H "Authorization: Bearer mentisdb_replace_me" \
  -H "Content-Type: application/json" \
  -H "Accept: application/json, text/event-stream" \
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}}'"#}</code></pre>
                                </div>
                                <p>
                                    "If the health check fails, fix the network (host, port, \
                                     firewall, " <code>"MENTISDB_BIND_HOST"</code> ") before touching \
                                     the client. If " <code>"tools/list"</code> " returns 401, the \
                                     token is missing, mistyped or revoked."
                                </p>

                                <h4>"2. Use HTTPS, or plain HTTP only on a private network"</h4>
                                <p>
                                    "The bearer token travels in every request. Use the HTTPS port \
                                     (" <code>"9473"</code> ") from anywhere on the internet. Use the \
                                     plain-HTTP MCP port (" <code>"9471"</code> ") only over a VPN, a \
                                     private network or an SSH tunnel, because the token is sent in \
                                     clear text. If your client rejects the daemon's self-signed \
                                     certificate for a remote IP or hostname, mint one that covers it \
                                     with " <code>"mentisdb cert <ip-or-domain>"</code> " (see the "
                                    <a href="/mentisdb/agent#cert-command">"certificate guide"</a> ") rather \
                                     than turning off certificate checks."
                                </p>
                                <div class="code-block">
                                    <pre><code>{r#"# Private network / VPN: plain HTTP is acceptable
claude mcp add-json mentisdb \
    '{"type":"http","url":"http://10.0.0.5:9471","headers":{"Authorization":"Bearer mentisdb_replace_me"}}' \
    --scope user

# Anything else: HTTPS
claude mcp add-json mentisdb \
    '{"type":"http","url":"https://my.mentisdb.com:9473","headers":{"Authorization":"Bearer mentisdb_replace_me"}}' \
    --scope user"#}</code></pre>
                                </div>

                                <h4>"3. Keep the token out of files you commit"</h4>
                                <p>
                                    "Put the token in your user-level client config, or reference an \
                                     environment variable from shared project config. Never commit a \
                                     token to a repository."
                                </p>
                                <p>"Claude Code project file " <code>".mcp.json"</code> " (variables are expanded when the server starts):"</p>
                                <div class="code-block">
                                    <pre><code>{r#"{
  "mcpServers": {
    "mentisdb": {
      "type": "http",
      "url": "https://my.mentisdb.com:9473",
      "headers": {
        "Authorization": "Bearer ${MENTISDB_TOKEN}"
      }
    }
  }
}"#}</code></pre>
                                </div>
                                <p>"Codex " <code>"~/.codex/config.toml"</code> " (reads the token from the environment):"</p>
                                <div class="code-block">
                                    <pre><code>{r#"[mcp_servers.mentisdb]
url = "https://my.mentisdb.com:9473"
bearer_token_env_var = "MENTISDB_TOKEN""#}</code></pre>
                                </div>
                                <p>"VS Code " <code>"mcp.json"</code> " (prompts once and stores the token securely):"</p>
                                <div class="code-block">
                                    <pre><code>{r#"{
  "inputs": [
    {
      "type": "promptString",
      "id": "mentisdb-token",
      "description": "MentisDB bearer token",
      "password": true
    }
  ],
  "servers": {
    "mentisdb": {
      "type": "http",
      "url": "https://my.mentisdb.com:9473",
      "headers": {
        "Authorization": "Bearer ${input:mentisdb-token}"
      }
    }
  }
}"#}</code></pre>
                                </div>

                                <h4>"4. Make sure the remote entry is the one in use"</h4>
                                <p>
                                    "Clients merge MCP entries from several scopes, and the narrower \
                                     scope wins. In Claude Code a local (per-project) or project "
                                    <code>"mentisdb"</code>
                                    " entry overrides your user-level one, so an old entry pointing at "
                                    <code>"http://127.0.0.1:9471"</code>
                                    " keeps that project on localhost (connection refused) even after \
                                     you configured the remote server. Check which entry is active and \
                                     remove the stale one:"
                                </p>
                                <div class="code-block">
                                    <pre><code>{r#"claude mcp get mentisdb               # scope, URL and status actually in use
claude mcp list
claude mcp remove mentisdb -s local    # or -s project for a .mcp.json entry"#}</code></pre>
                                </div>
                                <p>
                                    "A session that was already running keeps its old connection: \
                                     reconnect it with " <code>"/mcp"</code> " (or restart the \
                                     client). New sessions pick up the change automatically."
                                </p>
                                <p>
                                    "If the log shows "
                                    <code>"SSE stream disconnected: TimeoutError"</code>
                                    " over and over, the daemon is older than 0.12.2: the MCP event stream sent no \
                                     bytes while idle. Upgrade and restart the daemon; it then sends a "
                                    <code>": keepalive"</code>
                                    " comment every 15 seconds."
                                </p>

                                <h4>"5. Read the error"</h4>
                                <table class="config-table">
                                    <thead>
                                        <tr><th>"Symptom"</th><th>"Usual cause"</th><th>"Fix"</th></tr>
                                    </thead>
                                    <tbody>
                                        <tr>
                                            <td>"Connection refused / timeout"</td>
                                            <td>"Wrong host or port, a firewall, or a local entry still pointing at localhost"</td>
                                            <td>"Step 1, then step 4"</td>
                                        </tr>
                                        <tr>
                                            <td>"HTTP 401 Unauthorized"</td>
                                            <td>"Header missing, misspelled, without the " <code>"Bearer "</code> " prefix, or the token was revoked"</td>
                                            <td>"Check the header; run " <code>"mentisdb bearertoken list"</code> " on the server"</td>
                                        </tr>
                                        <tr>
                                            <td>"HTTP 403 from a browser"</td>
                                            <td>"A browser request from a host or Origin the daemon does not serve"</td>
                                            <td>"Use bearer tokens, or list the host in " <code>"MENTISDB_DASHBOARD_ALLOWED_HOSTS"</code></td>
                                        </tr>
                                        <tr>
                                            <td>"Certificate / TLS error"</td>
                                            <td>"The self-signed certificate does not cover the IP or hostname you use"</td>
                                            <td><code>"mentisdb cert <ip-or-domain>"</code> " on the server"</td>
                                        </tr>
                                        <tr>
                                            <td>"Tools work on one chain but fail on another"</td>
                                            <td>"The token is chain-scoped"</td>
                                            <td>"Issue a token that includes that chain (" <code>"--chain"</code> ")"</td>
                                        </tr>
                                        <tr>
                                            <td>"A tool call fails with JSON-RPC " <code>"-32602"</code> " and a message"</td>
                                            <td>"The request was wrong: an unknown skill or chain, a missing or malformed argument, an unregistered uploader. Since 0.13 the message says which; before, every such failure read " <code>"Internal server error"</code></td>
                                            <td>"Read the message and correct the call. A real server fault still hides its detail; look in the daemon log"</td>
                                        </tr>
                                        <tr>
                                            <td>"403 uploading a skill with a chain-scoped token"</td>
                                            <td>"The upload was global (" <code>"scope: global"</code> "); a chain-scoped token can only publish skills private to its own chain"</td>
                                            <td>"Upload with " <code>"scope: chain"</code> " (the default for such a token)"</td>
                                        </tr>
                                    </tbody>
                                </table>

                                <p>
                                    "The token registry already tracks creation, revocation, and last \
                                     successful use. Later versions can extend those records with \
                                     per-token request counters or chain-level usage stats without \
                                     changing the client authentication model."
                                </p>
                            </section>

                            // ── Web Dashboard ────────────────────────────────────────
                            <section class="docs-section" id="dashboard">
                                <h2 id="dashboard">"Web Dashboard"</h2>
                                <p>
                                    "The web dashboard is a self-contained single-page application \
                                     embedded directly in the MentisDB binary — no npm, no separate \
                                     process, no installation required. Open it in any browser at:"
                                </p>
                                <div class="code-block">
                                    <code>"https://127.0.0.1:9475/dashboard"</code>
                                </div>
                                <p>
                                    "The version number is displayed in the nav header. The dashboard \
                                     connects to the same daemon you already have running, and it keeps \
                                     showing newly appended thoughts while the daemon stays up — no \
                                     restart is required to see fresh chain counts or an agent's latest \
                                     thoughts."
                                </p>

                                <div class="docs-callout docs-callout-warning">
                                    <strong>"Security note: "</strong>
                                    "The dashboard is a read/write admin interface. Protect it with a \
                                     PIN ("
                                    <code>"MENTISDB_DASHBOARD_PIN"</code>
                                    ") or keep "
                                    <code>"MENTISDB_BIND_HOST=127.0.0.1"</code>
                                    " (the default) so it is never exposed to the network."
                                </div>

                                <h3 id="memory-view-3d">"3D Memory View"</h3>
                                <p>
                                    "Since 0.13, "<strong>"3D view"</strong>" on a chain's page (or the address "
                                    <code>"/dashboard#graph/<chain>"</code>") draws the chain as blocks from oldest to \
                                     newest, with one lane in depth per thought type and height by importance. The \
                                     hash chain joins the blocks, and arcs show refs and relations. Select a thought to \
                                     light up everything it links back to and to read it."
                                </p>
                                <ul>
                                    <li>"Drag to orbit, right-drag or Shift-drag to move, wheel or pinch to zoom."</li>
                                    <li>
                                        <strong>"Above"</strong>" ("<code>"V"</code>") looks straight down with every \
                                         lane on screen; dragging then moves around like a map. "
                                        <strong>"Fit"</strong>" ("<code>"F"</code>") shows the whole chain."
                                    </li>
                                    <li>"Filter by type, relation or agent, search, or space the blocks by time instead of order."</li>
                                    <li>
                                        "Up to 50,000 thoughts load at once; longer chains open at the newest end and \
                                         load other ranges on request. It needs a browser with WebGL 2."
                                    </li>
                                </ul>

    <h3>"PIN Protection"</h3>
                            <p>
                                "Set "
                                <code>"MENTISDB_DASHBOARD_PIN"</code>
                                " to any string. A login page appears automatically. Leave it unset \
                                 for open (localhost-only) access."
                            </p>
                            <div class="code-block">
                                <code>"MENTISDB_DASHBOARD_PIN=my-secret-pin mentisdb"</code>
                            </div>
                            <p>
                                "PIN verification uses constant-time comparison ("
                                <code>"subtle::ConstantTimeEq"</code>
                                ") to prevent timing attacks — the server does not leak information \
                                 about how many characters matched."
                            </p>
                            <p>
                                "The Settings API never returns the PIN: "
                                <code>"GET /dashboard/api/settings"</code>
                                " reports only whether one is set. Saving settings with the PIN field \
                                 left blank keeps the current PIN."
                            </p>

                            <h3 id="pin-guard">"Short PINs"</h3>
                            <p>
                                "Since 0.13, waiting out the rate limit does not help an attacker. While the PIN has \
                                 fewer than 12 characters, browsers that never signed in have 100 wrong guesses in \
                                 total, all together and across restarts. After that only browsers that signed in \
                                 before may try, and the login page says so. A browser is remembered for a year by a "
                                <code>"mentisdb_device"</code>" cookie. Command-line clients that send the PIN count \
                                 as unknown browsers."
                            </p>
                            <p>
                                "If you are locked out on a new browser, set a PIN of 12 or more characters, or delete "
                                <code>"dashboard-pin-guard.json"</code>" from the data directory, and restart the \
                                 daemon. New PINs saved from the Settings screen need at least 6 characters; a shorter \
                                 one you already have keeps working. Changing the PIN forgets every remembered browser. Wrong PINs are logged with the address they came \
                                 from."
                            </p>

                            <h3>"Login Rate Limiting"</h3>
                            <p>
                                "The "
                                <code>"/dashboard/login"</code>
                                " endpoint enforces rate limiting: 5 failed PIN attempts from one \
                                 client within a 5-minute window results in "
                                <strong>"HTTP 429 Too Many Requests"</strong>
                                " with "
                                <code>"Retry-After"</code>
                                ". Successful attempts reset the counter. A client is an IPv4 address \
                                 or an IPv6 "
                                <code>"/64"</code>
                                ", and the table holds at most 4,096 clients. On top of that, more than 50 \
                                 failures from all clients together in 5 minutes lock every PIN attempt \
                                 for 60 seconds, doubling per repeat up to an hour and forgiven after two \
                                 quiet hours (a signed-in session is unaffected). Use a long random PIN \
                                 (12 or more characters) on any dashboard reachable beyond localhost. "
                                <code>"X-Forwarded-For"</code>
                                " is ignored, so behind a reverse proxy all clients share the \
                                 proxy's address and one limit. Since 0.11 the PIN sent as "
                                <code>"Authorization: Bearer <pin>"</code>
                                " on any dashboard route (as the CLI does) shares the same limiter, so \
                                 the PIN cannot be guessed without limit through the API either."
                            </p>
                            <p>
                                "The login "
                                <code>"POST"</code>
                                " is under the same CSRF check as the dashboard API. The first signal \
                                 present decides: an "
                                <code>"Origin"</code>
                                " whose host matches the request ("
                                <code>"Origin: null"</code>
                                " counts as absent), else "
                                <code>"Sec-Fetch-Site: same-origin"</code>
                                " (set by browsers, not by pages), else a same-host "
                                <code>"Referer"</code>
                                ". Scripts that send none of these add "
                                <code>"X-MentisDB-Dashboard: 1"</code>
                                ". 0.11 fixes real browsers being refused with \"cross-origin request \
                                 rejected\" at login."
                            </p>

                            <h3 id="dashboard-security-headers">"Security Headers"</h3>
                            <p>
                                "Since 0.11 dashboard responses carry a Content-Security-Policy ("
                                <code>"frame-ancestors 'none'"</code>
                                ", "
                                <code>"base-uri 'none'"</code>
                                ", same-origin connections), "
                                <code>"X-Content-Type-Options: nosniff"</code>
                                ", "
                                <code>"X-Frame-Options: DENY"</code>
                                " and "
                                <code>"Referrer-Policy: same-origin"</code>
                                ". This stops other sites from framing the dashboard and adds a second \
                                 layer against script injection through stored text. Chains that have \
                                 private segments are shown only behind a PIN, and access \
                                 administration (see "
                                <a href="#public-private-chains">"Public & Private Chains"</a>
                                ") is PIN-only."
                            </p>

                            <h3 id="dashboard-allowed-hosts">"Host Allowlist"</h3>
                            <p>
                                "To block DNS-rebinding attacks, every dashboard route (pages, API \
                                 and login, GET included) returns "
                                <strong>"403"</strong>
                                " unless the request's "
                                <code>"Host"</code>
                                " header names this daemon. Since 0.11 the REST and MCP listeners use \
                                 the same list. Accepted hosts:"
                            </p>
                            <ul>
                                <li>
                                    <code>"localhost"</code>
                                    ", "
                                    <code>"127.0.0.1"</code>
                                    ", "
                                    <code>"[::1]"</code>
                                    ", and "
                                    <code>"my.mentisdb.com"</code>
                                    " on TLS listeners only"
                                </li>
                                <li>
                                    "the configured "
                                    <code>"MENTISDB_BIND_HOST"</code>
                                    "; when it is "
                                    <code>"0.0.0.0"</code>
                                    " or "
                                    <code>"::"</code>
                                    ", the machine's own interface IPs"
                                </li>
                                <li>
                                    "every entry of "
                                    <code>"MENTISDB_DASHBOARD_ALLOWED_HOSTS"</code>
                                    " (comma-separated), set in the environment or "
                                    <code>".env"</code>
                                    "; it is deliberately not editable from the Settings tab"
                                </li>
                            </ul>
                            <div class="code-block">
                                <code>"MENTISDB_DASHBOARD_ALLOWED_HOSTS=mentis.example.com,10.0.0.5 mentisdb"</code>
                            </div>
                            <p>
                                "A reverse proxy in front of the dashboard must preserve the \
                                 original "
                                <code>"Host"</code>
                                " header (or forward a name you list in "
                                <code>"MENTISDB_DASHBOARD_ALLOWED_HOSTS"</code>
                                ")."
                            </p>
                            <p>"How the MCP and REST listeners apply the list (0.11):"</p>
                            <ul>
                                <li>
                                    <strong>"MCP on a loopback bind (the default) "</strong>
                                    "refuses any other "
                                    <code>"Host"</code>
                                    " with "
                                    <code>"403 Forbidden host"</code>
                                    ", for every client, on "
                                    <code>"POST /"</code>
                                    ", the "
                                    <code>"GET /"</code>
                                    " event stream and the legacy "
                                    <code>"/tools/*"</code>
                                    " and "
                                    <code>"/resources/*"</code>
                                    " routes. If you reach a VPS by its public IP or domain through a \
                                     reverse proxy, add that name to "
                                    <code>"MENTISDB_DASHBOARD_ALLOWED_HOSTS"</code>
                                    " before the daemon starts; the MCP list is built at startup."
                                </li>
                                <li>
                                    <strong>"MCP on a wildcard bind "</strong>
                                    "("
                                    <code>"0.0.0.0"</code>
                                    " or "
                                    <code>"::"</code>
                                    ", as in Docker or on a LAN) does no "
                                    <code>"Host"</code>
                                    " check for programmatic clients, which reach the daemon by service \
                                     name or DHCP address."
                                </li>
                                <li>
                                    <strong>"REST on a loopback bind (the default) "</strong>
                                    "checks "
                                    <code>"Host"</code>
                                    " on every request, like MCP: "
                                    <code>"curl"</code>
                                    ", the CLI, agents and browsers alike get 403 unless the name is in \
                                     the list (a request with no "
                                    <code>"Host"</code>
                                    " passes). An nginx or Caddy in front of a loopback daemon forwards \
                                     the public name as "
                                    <code>"Host"</code>
                                    " by default: list that name, or have the proxy send "
                                    <code>"Host: 127.0.0.1:9472"</code>
                                    "."
                                </li>
                                <li>
                                    <strong>"REST on a wildcard bind, and MCP with bearer tokens off, "</strong>
                                    "refuse a request from a browser (one that carries "
                                    <code>"Origin"</code>
                                    " or "
                                    <code>"Sec-Fetch-Site"</code>
                                    ") unless its "
                                    <code>"Host"</code>
                                    " and "
                                    <code>"Origin"</code>
                                    " host are in the list. "
                                    <code>"curl"</code>
                                    ", the CLI and agents send neither header and are unaffected."
                                </li>
                                <li>
                                    "IPv6 entries match in canonical form ("
                                    <code>"2001:db8::7"</code>
                                    ", not "
                                    <code>"2001:0db8::7"</code>
                                    ")."
                                </li>
                            </ul>

                            <h3>"Disabling the Dashboard"</h3>
                                <div class="code-block">
                                    <code>"MENTISDB_DASHBOARD_PORT=0 mentisdb"</code>
                                </div>

                                <h3>"Sections"</h3>

                                <h4>"Chain Manager"</h4>
                                <p>
                                    "Lists all chains with live thought counts and agent counts. Click \
                                     a chain to open its Thought Explorer. You can bootstrap a new chain \
                                     or delete an existing one (a type-to-confirm safety gate prevents \
                                     accidental deletion). Click "
                                    <em>"↺ Refresh"</em>
                                    " to reload live counts."
                                </p>

                                <h4>"Thought Explorer"</h4>
                                <p>
                                    "Paginated table of all thoughts in a chain. Filter by any of the \
                                     31 ThoughtTypes using the grouped filter panel — each type is shown \
                                     with a coloured badge. The explorer also supports chain-scoped text \
                                     search plus a live agent dropdown; when text search is active it \
                                     returns hybrid ranked results and grouped context bundles instead of \
                                     a plain substring list. If a managed vector sidecar is enabled for \
                                     the chain, the ranking transparently blends lexical, graph, and \
                                     semantic vector signals. Click any row to open a detail modal showing \
                                     the full thought content, metadata, positional back-references \
                                     (displayed as "
                                    <em>"#N"</em>
                                    "), and typed relations (displayed as "
                                    <em>"kind → target_id (chain: other-chain)"</em>
                                    " for cross-chain edges), plus ranked-search provenance such as \
                                     score breakdowns, matched terms, graph distance, and bundle support \
                                     preview when the row came from search."
                                </p>

                                <h4>"Vector Sidecars"</h4>
                                <p>
                                    "Each chain page also has a "
                                    <strong>"Vector Sidecars"</strong>
                                    " panel for the daemon's managed embedding indexes. By default \
                                     `mentisdb` keeps a local `local-text-v1` sidecar in sync for each \
                                     chain it opens. Operators can expand the panel to inspect freshness, \
                                     indexed-thought counts, and the sidecar path; disable or re-enable \
                                     append-time sync; run "
                                    <strong>"Sync now"</strong>
                                    "; or "
                                    <strong>"Rebuild from scratch"</strong>
                                    " after an explicit delete-and-recreate confirmation."
                                </p>

                                <h4>"Agent Manager"</h4>
                                <p>
                                    "All registered agents grouped by chain. Click an agent to open \
                                     its detail page where you can edit its display name, description, \
                                     and owner; revoke or re-activate it; add or revoke Ed25519 signing \
                                     keys; browse its most recent thoughts; or copy that agent's memories \
                                     into another chain while preserving its metadata."
                                </p>

                                <h4>"Skills Registry"</h4>
                                <p>
                                    "The Skills page summary bar shows total, active, revoked, and \
                                     deprecated counts. Browse skills with their version count and \
                                     lifecycle status. Click a skill to view it with three tabs: "
                                    <strong>"Rendered"</strong>
                                    " (formatted Markdown), "
                                    <strong>"Source"</strong>
                                    " (raw text), and "
                                    <strong>"Diff"</strong>
                                    " (side-by-side version comparison). Deprecate or revoke a skill \
                                     with a confirmation step. After revoke, "
                                    <strong>"Delete"</strong>
                                    " on the list row or "
                                    <strong>"Delete Permanently…"</strong>
                                    " on the detail pane (type the skill id to confirm) removes the \
                                     skill and every version so the same "
                                    <code>"skill_id"</code>
                                    " can be uploaded again."
                                </p>

                                <h3>"Dashboard API"</h3>
                                <p>
                                    "The dashboard UI communicates with the daemon through a set of \
                                     internal browser APIs under "
                                    <code>"/dashboard/api/"</code>
                                    ". These endpoints are "
                                    <strong>"not"</strong>
                                    " intended for external scripting — they are an implementation \
                                     detail of the single-page dashboard. All endpoints require PIN \
                                     authentication when "
                                    <code>"MENTISDB_DASHBOARD_PIN"</code>
                                    " is set."
                                </p>
                                <ul>
                                    <li>
                                        <strong>"CSRF protection. "</strong>
                                        <code>"POST"</code>
                                        ", "
                                        <code>"PATCH"</code>
                                        " and "
                                        <code>"DELETE"</code>
                                        " calls must carry an "
                                        <code>"Origin"</code>
                                        " (or, without it, "
                                        <code>"Referer"</code>
                                        ") header whose host matches the request host. Clients \
                                         that send neither header, such as curl or scripts, must add "
                                        <code>"X-MentisDB-Dashboard: 1"</code>
                                        ". Anything else is rejected with 403."
                                    </li>
                                    <li>
                                        <strong>"Chain keys. "</strong>
                                        "Chains created from the dashboard (bootstrap, branch \
                                         target, copy-to target) must use only letters, digits, "
                                        <code>"_"</code>
                                        " and "
                                        <code>"-"</code>
                                        ", at most 128 characters; otherwise 400."
                                    </li>
                                    <li>
                                        <strong>"Paging. "</strong>
                                        <code>"per_page"</code>
                                        " is clamped to at most 500 and "
                                        <code>"page"</code>
                                        " to at most 1000."
                                    </li>
                                    <li>
                                        <strong>"Every setting is listed. "</strong>
                                        "The Settings screen shows every variable the daemon reads (since 0.12.2). \
                                         A setting the daemon reads only at startup, such as "
                                        <code>"MENTISDB_VERBOSE"</code>
                                        " or the update check, is labelled "
                                        <em>"restart required"</em>
                                        "; saving it writes the "<code>".env"</code>" file but changes nothing until \
                                         the daemon restarts."
                                    </li>
                                    <li>
                                        <strong>"Settings file. "</strong>
                                        "Settings saved from the dashboard go to "
                                        <code>"<MENTISDB_DIR>/.env"</code>
                                        ", written with mode "
                                        <code>"0600"</code>
                                        " because it can hold the PIN. Since 0.13 values are quoted \
                                         when needed, the file is replaced atomically, and an empty value deletes the \
                                         line. The daemon loads it at startup after any "
                                        <code>"./.env"</code>
                                        " in its working directory; neither file overrides a \
                                         variable already set in the shell."
                                    </li>
                                    <li>
                                        <strong>"Errors. "</strong>
                                        "500 responses say only "
                                        <code>"internal server error"</code>
                                        "; details go to the daemon log."
                                    </li>
                                </ul>

                                <h4>"Chains"</h4>
                                <table class="config-table">
                                    <thead>
                                        <tr>
                                            <th>"Method"</th>
                                            <th>"Path"</th>
                                            <th>"Description"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        <tr>
                                            <td><code>"GET"</code></td>
                                            <td><code>"/chains"</code></td>
                                            <td>"List all chains with live thought and agent counts"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"POST"</code></td>
                                            <td><code>"/chains"</code></td>
                                            <td>"Bootstrap a new chain; appends a Summary checkpoint if empty"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"GET"</code></td>
                                            <td><code>"/chains/{chain_key}"</code></td>
                                            <td>"Chain detail including vector sidecar statuses"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"DELETE"</code></td>
                                            <td><code>"/chains/{chain_key}"</code></td>
                                            <td>"Permanently delete a chain and deregister it"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"POST"</code></td>
                                            <td><code>"/chains/merge"</code></td>
                                            <td>"Merge all thoughts from source into target chain, then delete source"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"POST"</code></td>
                                            <td><code>"/chains/{chain_key}/import-markdown"</code></td>
                                            <td>"Import a MEMORY.md-formatted document as new thoughts"</td>
                                        </tr>
                                    </tbody>
                                </table>

                                <h4>"Vector Sidecars"</h4>
                                <table class="config-table">
                                    <thead>
                                        <tr>
                                            <th>"Method"</th>
                                            <th>"Path"</th>
                                            <th>"Description"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        <tr>
                                            <td><code>"POST"</code></td>
                                            <td><code>"/chains/{chain_key}/vectors/{provider_key}/enable"</code></td>
                                            <td>"Enable append-time sync for a managed vector sidecar"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"POST"</code></td>
                                            <td><code>"/chains/{chain_key}/vectors/{provider_key}/disable"</code></td>
                                            <td>"Disable append-time sync for a managed vector sidecar"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"POST"</code></td>
                                            <td><code>"/chains/{chain_key}/vectors/{provider_key}/sync"</code></td>
                                            <td>"Run an immediate sync pass for a managed vector sidecar"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"POST"</code></td>
                                            <td><code>"/chains/{chain_key}/vectors/{provider_key}/rebuild"</code></td>
                                            <td>"Rebuild a vector sidecar from scratch (requires confirm_delete)"</td>
                                        </tr>
                                    </tbody>
                                </table>

                                <h4>"Thoughts & Search"</h4>
                                <table class="config-table">
                                    <thead>
                                        <tr>
                                            <th>"Method"</th>
                                            <th>"Path"</th>
                                            <th>"Description"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        <tr>
                                            <td><code>"GET"</code></td>
                                            <td><code>"/chains/{chain_key}/thoughts"</code></td>
                                            <td>"Paginated thought listing, filterable by ThoughtType and scope"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"GET"</code></td>
                                            <td><code>"/chains/{chain_key}/search"</code></td>
                                            <td>"Ranked hybrid search with context bundles when text is provided. Supports as_of for point-in-time queries and scope for scope-filtered results"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"GET"</code></td>
                                            <td><code>"/chains/{chain_key}/search/bundles"</code></td>
                                            <td>"Seed-anchored context bundles for a search query. Supports as_of and scope parameters"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"GET"</code></td>
                                            <td><code>"/chains/{chain_key}/search/agents"</code></td>
                                            <td>"Live thought authors merged with registry display names"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"GET"</code></td>
                                            <td><code>"/thoughts/{chain_key}/{thought_id}"</code></td>
                                            <td>"Retrieve a single thought by UUID"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"GET"</code></td>
                                            <td><code>"/chains/{chain_key}/agents/{agent_id}/thoughts"</code></td>
                                            <td>"Paginated thoughts authored by a specific agent"</td>
                                        </tr>
                                    </tbody>
                                </table>

                                <h4>"Agents"</h4>
                                <table class="config-table">
                                    <thead>
                                        <tr>
                                            <th>"Method"</th>
                                            <th>"Path"</th>
                                            <th>"Description"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        <tr>
                                            <td><code>"GET"</code></td>
                                            <td><code>"/agents"</code></td>
                                            <td>"All registered agents across all chains, grouped by chain"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"POST"</code></td>
                                            <td><code>"/agents"</code></td>
                                            <td>"Create or update an agent registry entry"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"GET"</code></td>
                                            <td><code>"/agents/{chain_key}"</code></td>
                                            <td>"All agents registered on a specific chain"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"GET"</code></td>
                                            <td><code>"/agents/{chain_key}/{agent_id}"</code></td>
                                            <td>"Single agent detail with live thought count"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"PATCH"</code></td>
                                            <td><code>"/agents/{chain_key}/{agent_id}"</code></td>
                                            <td>"Update display name, description, or owner of an agent"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"POST"</code></td>
                                            <td><code>"/agents/{chain_key}/{agent_id}/revoke"</code></td>
                                            <td>"Mark an agent as revoked"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"POST"</code></td>
                                            <td><code>"/agents/{chain_key}/{agent_id}/activate"</code></td>
                                            <td>"Mark an agent as active"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"POST"</code></td>
                                            <td><code>"/agents/{chain_key}/{agent_id}/keys"</code></td>
                                            <td>"Register a new Ed25519 public verification key on an agent"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"DELETE"</code></td>
                                            <td><code>"/agents/{chain_key}/{agent_id}/keys/{key_id}"</code></td>
                                            <td>"Revoke a public key from an agent"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"GET"</code></td>
                                            <td><code>"/agents/{chain_key}/{agent_id}/memory-markdown"</code></td>
                                            <td>"Export an agent's thoughts as a MEMORY.md Markdown document"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"POST"</code></td>
                                            <td><code>"/agents/{chain_key}/{agent_id}/copy-to/{target_chain_key}"</code></td>
                                            <td>"Copy all of an agent's thoughts to another chain"</td>
                                        </tr>
                                    </tbody>
                                </table>

                                <h4>"Skills"</h4>
                                <table class="config-table">
                                    <thead>
                                        <tr>
                                            <th>"Method"</th>
                                            <th>"Path"</th>
                                            <th>"Description"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        <tr>
                                            <td><code>"GET"</code></td>
                                            <td><code>"/skills"</code></td>
                                            <td>"List all registered skills with version count and status"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"POST"</code></td>
                                            <td><code>"/skills"</code></td>
                                            <td>"Upload a new skill version (Markdown or JSON)"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"GET"</code></td>
                                            <td><code>"/skills/{skill_id}"</code></td>
                                            <td>"Get skill summary and latest content"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"GET"</code></td>
                                            <td><code>"/skills/{skill_id}/versions"</code></td>
                                            <td>"Full version history for a skill"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"GET"</code></td>
                                            <td><code>"/skills/{skill_id}/diff"</code></td>
                                            <td>"Unified diff between two skill versions"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"POST"</code></td>
                                            <td><code>"/skills/{skill_id}/revoke"</code></td>
                                            <td>"Mark a skill as revoked (content preserved for audit)"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"POST"</code></td>
                                            <td><code>"/skills/{skill_id}/deprecate"</code></td>
                                            <td>"Mark a skill as deprecated"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"DELETE"</code></td>
                                            <td><code>"/skills/{skill_id}"</code></td>
                                            <td>"Permanently delete a skill and all versions (same skill_id can be re-uploaded)"</td>
                                        </tr>
                                    </tbody>
                                </table>

                                <h4>"Version"</h4>
                                <table class="config-table">
                                    <thead>
                                        <tr>
                                            <th>"Method"</th>
                                            <th>"Path"</th>
                                            <th>"Description"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        <tr>
                                            <td><code>"GET"</code></td>
                                            <td><code>"/version"</code></td>
                                            <td>"Returns the crate version baked in at compile time"</td>
                                        </tr>
                                    </tbody>
                                </table>

                                <div class="docs-callout docs-callout-warning">
                                    <strong>"Note: "</strong>
                                    "All paths are relative to "
                                    <code>"/dashboard/api"</code>
                                    ". When a PIN is set, every endpoint requires either an "
                                    <code>"Authorization: Bearer &lt;pin&gt;"</code>
                                    " header or a valid "
                                    <code>"mentisdb_pin"</code>
                                    " cookie. Without a PIN the dashboard is open on localhost."
                                </div>
                            </section>


                            // ── Import MEMORY.md ─────────────────────────────────────
                            <section class="docs-section" id="import-memory-md">
                                <h2 id="import-memory-md">"Import MEMORY.md"</h2>
                                <p>
                                    "The chain detail page in the dashboard has a "
                                    <strong>"📥 Import MEMORY.md"</strong>
                                    " button. Use it to bulk-import an existing Markdown memory file \
                                     into the chain — no CLI or API calls required."
                                </p>

                                <h3>"How to use it"</h3>
                                <ol>
                                    <li>
                                        "Open the dashboard at "
                                        <code>"https://127.0.0.1:9475/dashboard"</code>
                                        " and click into a chain."
                                    </li>
                                    <li>
                                        "Click "
                                        <strong>"📥 Import MEMORY.md"</strong>
                                        " — a modal appears."
                                    </li>
                                    <li>
                                        "Paste your Markdown content into the text area."
                                    </li>
                                    <li>
                                        "Enter a "
                                        <strong>"Default Agent ID"</strong>
                                        " — all imported thoughts are attributed to this agent. \
                                         The agent must already be registered in the chain."
                                    </li>
                                    <li>
                                        "Click "
                                        <strong>"Import"</strong>
                                        " — the dashboard reports how many thoughts were created."
                                    </li>
                                </ol>

                                <h3>"Expected format"</h3>
                                <p>
                                    "Any Markdown file where each top-level or second-level heading \
                                     introduces a distinct memory. The "
                                    <code>"mentisdb_memory_markdown"</code>
                                    " MCP tool produces this format automatically, as does any \
                                     MentisDB export. Example:"
                                </p>
                                <div class="code-block">
                                    <pre><code>{r#"## LessonLearned — 2025-01-10
Use `signal()` not `create_signal()` in Leptos 0.7.
All `create_*` APIs were removed in the 0.7 redesign.

## Decision — 2025-01-11
Adopted binary storage adapter for production.
Rationale: binary is the only supported format for new chains."#}</code></pre>
                                </div>
                                <p>
                                    "After import the memories are fully indexed — searchable, \
                                     filterable by ThoughtType, and attributable by agent — exactly \
                                     like any thought appended via MCP or API."
                                </p>

                                <div class="docs-callout docs-callout-tip">
                                    <strong>"Migrating from a MEMORY.md workflow: "</strong>
                                    "If you previously kept project memory in a hand-edited "
                                    <code>"MEMORY.md"</code>
                                    " file, use this button once to seed your chain. From that point \
                                     forward let MentisDB be the source of truth — the agent writes \
                                     directly to the chain, and you export with "
                                    <code>"mentisdb_memory_markdown"</code>
                                    " whenever you need a portable snapshot."
                                </div>
                            </section>

                            // ── Backup & Restore ──────────────────────────────────
                            <section class="docs-section" id="backup-restore">
                                <h2 id="backup-restore">"Backup & Restore"</h2>
                                <p>
                                    "MentisDB stores all chain data on disk under "
                                    <code>"~/.cloudllm/mentisdb/"</code>
                                    ". Back up that directory at any time using the built-in "
                                    <code>"mentisdb backup"</code>
                                    " command, and restore from a backup with "
                                    <code>"mentisdb restore"</code>
                                    "."
                                </p>

                                <h3>"Archive format"</h3>
                                <p>
                                    "Backups are standard ZIP archives with a "
                                    <code>".mentis"</code>
                                    " extension. Each archive contains a SHA-256 manifest ("
                                    <code>"MENTISDB_MANIFEST.txt"</code>
                                    ") listing every file path and its digest, so integrity can be verified after download or copy."
                                </p>

                                <h3>"mentisdb backup"</h3>
                                <div class="code-block">
                                    <code>"mentisdb backup [-o &lt;path&gt;] [--dir &lt;path&gt;] [--flush] [--include-tls]"</code>
                                </div>
                                <table class="config-table">
                                    <thead>
                                        <tr>
                                            <th>"Argument"</th>
                                            <th>"Description"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        <tr>
                                            <td><code>"source_dir"</code></td>
                                            <td>"Path to the MentisDB data directory to back up (e.g. "
                                                <code>"~/.cloudllm/mentisdb"</code>
                                                ")"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"output_path"</code></td>
                                            <td>"Optional output path for the "
                                                <code>".mentis"</code>
                                                " archive. Defaults to "
                                                <code>"~/.cloudllm/mentisdb/backup-&lt;timestamp&gt;.mentis"</code>
                                                "."</td>
                                        </tr>
                                    </tbody>
                                </table>

                                <h4>"Options"</h4>
                                <table class="config-table">
                                    <thead>
                                        <tr>
                                            <th>"Flag"</th>
                                            <th>"Description"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        <tr>
                                            <td><code>"--flush"</code></td>
                                            <td>
                                                "Detects if "
                                                <code>"mentisdb"</code>
                                                " is running on the local machine. If so, calls "
                                                <code>"POST /v1/admin/flush"</code>
                                                " to force a durability flush before archiving. The backup then proceeds with the daemon either stopped or freshly flushed. Use this to ensure the archive captures all committed thoughts. With "
                                                <code>"MENTISDB_BEARER_TOKEN_ACCESS=true"</code>
                                                " the flush endpoint requires a global token: set "
                                                <code>"MENTISDB_BEARER_TOKEN"</code>
                                                " to one and the CLI sends it as "
                                                <code>"Authorization: Bearer <token>"</code>
                                                " (e.g. "
                                                <code>"MENTISDB_BEARER_TOKEN=mentisdb_global_token mentisdb backup"</code>
                                                "). Since 0.15.0 the flush is required: when a daemon uses the directory and cannot be flushed, the backup exits with an error and writes no archive. The daemon is found on whatever port it runs, and the token goes only to an address of this machine. "
                                                <code>"mentisdb restore"</code>
                                                " refuses while a daemon uses the data directory, and checks that before it asks about overwriting."
                                            </td>
                                        </tr>
                                        <tr>
                                            <td><code>"--include-tls"</code></td>
                                            <td>
                                                "Include TLS certificate and private key files in the archive. By default these are excluded (they are machine-specific and should be re-generated on the target machine). This flag is opt-in so you consciously choose to include them."
                                            </td>
                                        </tr>
                                    </tbody>
                                </table>

                                <h3>"What a backup guarantees (0.15.0)"</h3>
                                <ul>
                                    <li>"A backup taken while the daemon writes can be restored: each file is read once, and a chain ends at its last complete record."</li>
                                    <li>"A backup that fails keeps the archive it was replacing."</li>
                                    <li>"A folder that cannot be read, or a data directory that does not exist, fails the backup instead of leaving a gap in it."</li>
                                    <li>"Files over 4 GiB can be backed up."</li>
                                </ul>

                                <h3>"mentisdb restore"</h3>
                                <div class="code-block">
                                    <code>"mentisdb restore &lt;archive.mentis&gt; [--dir &lt;path&gt;] [--overwrite] [--yes]"</code>
                                </div>
                                <table class="config-table">
                                    <thead>
                                        <tr>
                                            <th>"Argument"</th>
                                            <th>"Description"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        <tr>
                                            <td><code>"archive_path"</code></td>
                                            <td>"Path to the "
                                                <code>".mentis"</code>
                                                " archive to restore."</td>
                                        </tr>
                                        <tr>
                                            <td><code>"target_dir"</code></td>
                                            <td>"Directory to extract the archive into."</td>
                                        </tr>
                                    </tbody>
                                </table>

                                <h4>"Options"</h4>
                                <table class="config-table">
                                    <thead>
                                        <tr>
                                            <th>"Flag"</th>
                                            <th>"Description"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        <tr>
                                            <td><code>"--overwrite"</code></td>
                                            <td>"Allow same-path chain files to be replaced when a safe suffix merge is not possible. The local registry is still preserved and merged."</td>
                                        </tr>
                                        <tr>
                                            <td><code>"--yes"</code></td>
                                            <td>"Skip interactive confirmation prompts while keeping the default preserve-and-merge behavior."</td>
                                        </tr>
                                    </tbody>
                                </table>

                                <h3>"Interactive restore behavior"</h3>
                                <p>
                                    "When restoring into an empty directory, MentisDB imports the full instance. \
                                     When restoring into an existing instance, MentisDB preserves the local \
                                     registry, uses the backup registry as a hint, adds new chains, appends \
                                     verified same-key suffixes, ignores older backup chains, and imports \
                                     same-name chains with different genesis under a non-conflicting "
                                    <code>"-imported"</code>
                                    " chain key."
                                </p>

                                <h3>"Restore safety limits"</h3>
                                <ul>
                                    <li>"Archives that declare any entry larger than 64 GiB, or more than 256 GiB in total, are rejected before extraction."</li>
                                    <li>"The manifest may be at most 8 MiB and list at most 100,000 files."</li>
                                    <li>"Every size the manifest declares must equal the entry's uncompressed size in the ZIP; a mismatch rejects the archive."</li>
                                    <li>"On Unix, free disk space on the target filesystem is checked against the manifest's total size before anything is extracted."</li>
                                    <li>"Restore refuses to write through a symlink anywhere under the target directory."</li>
                                    <li>
                                        "Files are staged in a "
                                        <code>".mentisdb-restore-<uuid>"</code>
                                        " directory created beside the target (same filesystem) and moved into place from there."
                                    </li>
                                </ul>

                                <h3>"Example commands"</h3>
                                <div class="code-block">
                                    <pre><code>{r#"# Create a backup (archive written to ./mentisdb-2026-04-28-153022.mentis)
mentisdb backup

# Create a backup to a specific path
mentisdb backup -o /tmp/my-mentisdb-backup.mentis

# Create a backup from a specific source directory
mentisdb backup --dir ~/.cloudllm/mentisdb -o /tmp/backup.mentis

# Create a backup with a running daemon flush first
mentisdb backup --flush

# Include TLS material in the backup (machine-specific — restore on same machine)
mentisdb backup --include-tls

# Restore a backup (daemon must be stopped)
mentisdb restore /tmp/my-mentisdb-backup.mentis

# Restore to a specific directory
mentisdb restore /tmp/my-mentisdb-backup.mentis --dir ~/.cloudllm/mentisdb

# Restore, allowing same-path chain overwrite when safe merge is impossible
mentisdb restore /tmp/my-mentisdb-backup.mentis --overwrite"#}</code></pre>
                                </div>

                                <h3>"Security note on --include-tls"</h3>
                                <p>
                                    "TLS certificates and private keys are machine-specific. Including them in a backup is only appropriate when restoring to the same physical machine. If you restore to a new machine, omit "
                                    <code>"--include-tls"</code>
                                    " and let MentisDB auto-generate a fresh certificate on first start — then re-trust it on that machine."
                                </p>

                                <div class="docs-callout docs-callout-tip">
                                    <strong>"Back up before destructive operations."</strong>
                                    " Run "
                                    <code>"mentisdb backup"</code>
                                    " before any chain merge, chain deletion, skill revocation, or daemon self-update that involves storage format changes. Backups take only seconds and let you recover exactly where you were if something goes wrong."
                                </div>
                            </section>

                            // ── Chain Migrations ─────────────────────────────────────
                            <section class="docs-section" id="chain-migrations">
                                <h2 id="chain-migrations">"Chain Migrations"</h2>
                                <p>
                                    "A release may need to rewrite chain files (a newer thought layout, a \
                                     better hash algorithm, JSONL to binary). Since 0.11 the daemon does \
                                     that in the background: it starts in about a second, keeps serving \
                                     every other chain, says what it is doing, and can always go back. \
                                     Measured: a 600,000-thought legacy chain finished migrating 17 seconds \
                                     after a start that took under a second."
                                </p>

                                <h3>"What you will see"</h3>
                                <ul>
                                    <li>
                                        "Chains that need work are queued and migrated by a small worker pool ("
                                        <code>"MENTISDB_MIGRATION_CONCURRENCY"</code>
                                        ", default 2)."
                                    </li>
                                    <li>
                                        "A request for a chain that is still migrating gets "
                                        <strong>"HTTP 503"</strong>
                                        " with a "
                                        <code>"Retry-After"</code>
                                        " header and "
                                        <code>"{\"retry_after_secs\": 5, \"migration\": {\"state\": \"migrating\", \"percent\": 42, ...}}"</code>
                                        "; MCP clients get the same text as a tool error. Retry after the \
                                         delay. A chain that is not migrating is never delayed."
                                    </li>
                                    <li>
                                        "Progress is logged, shown in the TUI and on a dashboard banner, and \
                                         reported by "
                                        <code>"mentisdb migrate status"</code>
                                        ", "
                                        <code>"GET /v1/migrations"</code>
                                        " and the "
                                        <code>"mentisdb_migration_status"</code>
                                        " MCP tool (global token)."
                                    </li>
                                </ul>

                                <h3>"Why it is safe"</h3>
                                <ul>
                                    <li>
                                        <strong>"Backup first. "</strong>
                                        "The original chain file is hard-linked (or copied) to "
                                        <code>"<MENTISDB_DIR>/migrations/backup/<chain>/"</code>
                                        " before anything is replaced, and kept "
                                        <code>"MENTISDB_MIGRATION_BACKUP_RETENTION_DAYS"</code>
                                        " days (default 14, "
                                        <code>"0"</code>
                                        " keeps it forever)."
                                    </li>
                                    <li>
                                        <strong>"Journaled and resumable. "</strong>
                                        "Each chain moves through planned, backed up, staged, committed and \
                                         finalized. The upgraded chain is streamed to a staging file, verified \
                                         end to end, then swapped in with one atomic rename. A kill at any step \
                                         is resumed or discarded on the next start; a chain interrupted three \
                                         times is quarantined instead of crash-looping."
                                    </li>
                                    <li>
                                        <strong>"Never launders corruption. "</strong>
                                        "A stored hash that does not verify (corruption or tampering), or a \
                                         migration that would invalidate a signature, refuses the migration \
                                         and leaves the chain byte-for-byte untouched. A failing chain is \
                                         reported and answers with a 503 naming the fix; the other chains and \
                                         the daemon carry on."
                                    </li>
                                    <li>
                                        <strong>"Downgrades are refused. "</strong>
                                        "A chain or data directory written by a newer release is not opened \
                                         by an older one that has this check; it says so and exits."
                                    </li>
                                    <li>
                                        "Derived data (vector sidecars, HNSW graphs, the implicit-edge \
                                         overlay, lexical indexes) is rebuilt lazily in the background when a \
                                         chain's hashes change."
                                    </li>
                                </ul>

                                <h3>"Operator commands"</h3>
                                <div class="code-block">
                                    <pre><code>{r#"mentisdb migrate status                 # what needs, is in, or finished a migration
mentisdb migrate run --dry-run          # rehearse: check hashes and signatures, write nothing
mentisdb migrate run [--chain KEY]      # migrate now (resumes interrupted runs)
mentisdb migrate verify                 # re-check every hash link of the live chains
mentisdb migrate retry --chain KEY      # clear a quarantine; migrated on the next run
mentisdb migrate skip --chain KEY       # leave a chain alone and unavailable until retried
mentisdb migrate rollback --chain KEY   # restore the backup (stop the daemon first)
mentisdb migrate purge-backups          # delete preserved originals of finished migrations"#}</code></pre>
                                </div>
                                <p>
                                    <code>"mentisdb migrate status --url http://127.0.0.1:9472"</code>
                                    " asks a running daemon. "
                                    <code>"rollback"</code>
                                    " refuses once new thoughts were appended to the migrated chain unless \
                                     you pass "
                                    <code>"--force"</code>
                                    ", which discards them. Over REST, "
                                    <code>"POST /v1/migrations/retry"</code>
                                    " and "
                                    <code>"POST /v1/migrations/skip"</code>
                                    " take a "
                                    <code>"chain_key"</code>
                                    " (global token)."
                                </p>

                                <h3 id="one-daemon-per-data-dir">"One daemon per data directory"</h3>
                                <p>
                                    "Two processes appending to the same hash chain corrupt it, so the \
                                     daemon holds an operating-system lock on "
                                    <code>"<data dir>/mentisdb.lock"</code>
                                    " for its whole life. The OS releases it when the process exits or is \
                                     killed, so a crash leaves nothing to clean up."
                                </p>
                                <table class="config-table">
                                    <thead>
                                        <tr>
                                            <th>"Process"</th>
                                            <th>"While another process holds the directory"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        <tr>
                                            <td>"A second daemon"</td>
                                            <td>"Refuses to start; the message names the holder's pid and the directory"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"--offline"</code>" operator commands, "<code>"restore"</code></td>
                                            <td>"Refuse before touching any file"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"migrate run"</code>", "<code>"retry"</code>", "<code>"skip"</code>", "<code>"rollback"</code>", "<code>"purge-backups"</code></td>
                                            <td>"Refuse; the daemon runs its own migrations"</td>
                                        </tr>
                                        <tr>
                                            <td><code>"migrate status"</code>", "<code>"migrate verify"</code>", "<code>"migrate run --dry-run"</code></td>
                                            <td>"Read-only, always allowed"</td>
                                        </tr>
                                    </tbody>
                                </table>
                                <p>
                                    "The lock is advisory and network filesystems may not honour it, so \
                                     keep the data directory on a local disk."
                                </p>
                            </section>

                            // ── Connecting AI Tools ──────────────────────────────────
                            <section class="docs-section" id="connecting">
                                <h2 id="connecting">"Connecting AI Tools"</h2>
                                <p>
                                    "Once the daemon is running, connect your AI tools via MCP. The fastest \
                                     path is to let MentisDB detect what is installed and configure it \
                                     automatically. Alternatively, configure any tool manually."
                                </p>

                                // ── Automated setup ──────────────────────────────────
                                <h3 id="connecting-automated">"Automated Setup (Recommended)"</h3>
                                <p>
                                    "MentisDB ships with two built-in commands that detect which clients are \
                                     installed on your machine and write the correct MCP configuration for you."
                                </p>

                                <h4>"Setup Wizard"</h4>
                                <p>
                                    "Interactive. Scans your machine, shows every detected tool, lets you \
                                     choose which to configure, and applies changes with your confirmation."
                                </p>
                                <div class="code-block">
                                    <code>"mentisdb wizard"</code>
                                </div>
                                <p>
                                    "Accept all defaults and skip already-configured integrations (non-interactive):"
                                </p>
                                <div class="code-block">
                                    <code>"mentisdb wizard --yes"</code>
                                </div>
                                <p>
                                    "Point all selected integrations at a custom MCP URL:"
                                </p>
                                <div class="code-block">
                                    <code>"mentisdb wizard --url https://my.mentisdb.com:9473"</code>
                                </div>

                                <h4>"Setup One Agent"</h4>
                                <p>
                                    "Target a specific integration by name. Prints a plan first, then writes \
                                     the config file. Use "
                                    <code>"--dry-run"</code>
                                    " to preview without touching anything."
                                </p>
                                <div class="code-block">
                                    <code>"mentisdb setup claude-code"</code>
                                </div>
                                <p>"Setup all detected agents at once:"</p>
                                <div class="code-block">
                                    <code>"mentisdb setup all"</code>
                                </div>
                                <p>"Preview what would be written without writing anything:"</p>
                                <div class="code-block">
                                    <code>"mentisdb setup all --dry-run"</code>
                                </div>
                                <p>"Use a custom MCP URL:"</p>
                                <div class="code-block">
                                    <code>"mentisdb setup all --url https://my.mentisdb.com:9473"</code>
                                </div>

                                <h4>"Supported integrations"</h4>
                                <p>
                                    "Use any of these names with "
                                    <code>"mentisdb setup"</code>
                                    ":"
                                </p>
                                <table class="config-table">
                                    <thead>
                                        <tr>
                                            <th>"Name"</th>
                                            <th>"Tool"</th>
                                            <th>"Config location"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        <tr>
                                            <td><code>"claude-code"</code></td>
                                            <td>"Claude Code CLI"</td>
                                            <td><code>"~/.claude.json"</code></td>
                                        </tr>
                                        <tr>
                                            <td><code>"claude-desktop"</code></td>
                                            <td>"Claude for Desktop"</td>
                                            <td><code>"~/Library/Application Support/Claude/claude_desktop_config.json"</code></td>
                                        </tr>
                                        <tr>
                                            <td><code>"codex"</code></td>
                                            <td>"OpenAI Codex CLI"</td>
                                            <td><code>"~/.codex/config.toml"</code></td>
                                        </tr>
                                        <tr>
                                            <td><code>"copilot"</code></td>
                                            <td>"GitHub Copilot CLI"</td>
                                            <td><code>"~/.copilot/mcp-config.json"</code></td>
                                        </tr>
                                        <tr>
                                            <td><code>"gemini"</code></td>
                                            <td>"Google Gemini CLI"</td>
                                            <td><code>"~/.gemini/settings.json"</code></td>
                                        </tr>
                                        <tr>
                                            <td><code>"opencode"</code></td>
                                            <td>"OpenCode"</td>
                                            <td><code>"~/.config/opencode/opencode.json"</code></td>
                                        </tr>
                                        <tr>
                                            <td><code>"qwen"</code></td>
                                            <td>"Qwen Code Assistant"</td>
                                            <td><code>"~/.qwen/settings.json"</code></td>
                                        </tr>
                                        <tr>
                                            <td><code>"vscode-copilot"</code></td>
                                            <td>"VS Code + Copilot"</td>
                                            <td>
                                                <code>"~/Library/Application Support/Code/User/mcp.json"</code>
                                                " (macOS) · "
                                                <code>"~/.config/Code/User/mcp.json"</code>
                                                " (Linux) · "
                                                <code>"%APPDATA%\\Code\\User\\mcp.json"</code>
                                                " (Windows)"
                                            </td>
                                        </tr>
                                    </tbody>
                                </table>

                                <h4>"How it works"</h4>
                                <p>
                                    "Both commands use "
                                    <code>"PathEnvironment"</code>
                                    " to resolve paths consistently — honouring "
                                    <code>"HOME"</code>
                                    ", "
                                    <code>"XDG_CONFIG_HOME"</code>
                                    ", "
                                    <code>"USERPROFILE"</code>
                                    ", and "
                                    <code>"APPDATA"</code>
                                    " on their respective platforms. They detect whether an integration is \
                                     already configured, is installed but unconfigured, or is not present, \
                                     and adapt their output accordingly. They never overwrite an existing \
                                     MentisDB entry without explicit confirmation."
                                </p>

                                // ── Manual setup ────────────────────────────────────
                                <h3 id="connecting-manual">"Manual MCP Configuration"</h3>
                                <p>
                                    "If you prefer to configure manually, or need a custom URL, copy the \
                                     relevant snippet below. All tools connect to "
                                    <code>"http://127.0.0.1:9471"</code>
                                    " by default (HTTP, localhost). After trusting the self-signed TLS \
                                     certificate you can use "
                                    <code>"https://my.mentisdb.com:9473"</code>
                                    " instead."
                                </p>

                                <h4>"Claude for Desktop"</h4>
                                <p>
                                    "Claude for Desktop supports two connection modes. "
                                    <strong>"Stdio mode (recommended)"</strong>
                                    " requires no daemon, no Node.js, and no mcp-remote — just point \
                                     Claude Desktop at the "
                                    <code>"mentisdb"</code>
                                    " binary. The stdio process automatically detects a running daemon \
                                     and proxies to it, or launches one in the background if none is found."
                                </p>

                                <h5>"Option 1: Stdio mode (recommended)"</h5>
                                <p>"Edit your "
                                    <code>"claude_desktop_config.json"</code>
                                    " and add:"
                                </p>
                                <div class="code-block">
                                    <pre><code>{r#"{
  "mcpServers": {
    "mentisdb": {
      "command": "mentisdb",
      "args": ["--mode", "stdio"]
    }
  }
}"#}</code></pre>
                                </div>
                                <p>"That's it. No daemon pre-start, no TLS config, no Node.js dependency. \
                                 The stdio process handles everything."</p>

                                <h5>"Option 2: HTTP via mcp-remote"</h5>
                                <p>
                                    "If you prefer the HTTP transport (e.g. for a remote daemon), use the "
                                    <a href="https://www.npmjs.com/package/mcp-remote" target="_blank" rel="noopener noreferrer">
                                        <code>"mcp-remote"</code>
                                    </a>
                                    " bridge. This requires Node.js >= 20."
                                </p>

                                <p>"Install mcp-remote globally:"</p>
                                <div class="code-block">
                                    <pre><code>"npm install -g mcp-remote"</code></pre>
                                </div>

                                <p>"Config file location by OS:"</p>
                                <ul>
                                    <li>
                                        <strong>"macOS: "</strong>
                                        <code>"~/Library/Application Support/Claude/claude_desktop_config.json"</code>
                                    </li>
                                    <li>
                                        <strong>"Windows: "</strong>
                                        <code>"%APPDATA%\\Claude\\claude_desktop_config.json"</code>
                                    </li>
                                    <li>
                                        <strong>"Linux: "</strong>
                                        <code>"~/.config/Claude/claude_desktop_config.json"</code>
                                    </li>
                                </ul>

                                <h5>"macOS (mcp-remote)"</h5>
                                <div class="code-block">
                                    <pre><code>{r#"{
  "mcpServers": {
    "mentisdb": {
      "command": "/opt/homebrew/bin/mcp-remote",
      "args": ["https://my.mentisdb.com:9473"],
      "env": { "NODE_TLS_REJECT_UNAUTHORIZED": "0" }
    }
  }
}"#}</code></pre>
                                </div>
                                <div class="docs-callout">
                                    "The "
                                    <code>"NODE_TLS_REJECT_UNAUTHORIZED: \"0\""</code>
                                    " env var is required because MentisDB uses a self-signed TLS \
                                     certificate. Node.js rejects self-signed certs by default; this \
                                     env var disables that check for the mcp-remote process only. \
                                     Alternatively, add the MentisDB cert to your system keychain (see \
                                     the HTTPS & TLS section above) and remove the env block."
                                </div>
                                <p>
                                    "If you installed Node.js via "
                                    <code>"nvm"</code>
                                    " or a non-Homebrew path, find the mcp-remote binary with:"
                                </p>
                                <div class="code-block">
                                    <pre><code>"which mcp-remote"</code></pre>
                                </div>
                                <p>"and use that full path as the "
                                    <code>"command"</code>
                                    " value."
                                </p>

                                <h5>"Windows (mcp-remote)"</h5>
                                <div class="code-block">
                                    <pre><code>{r#"{
  "mcpServers": {
    "mentisdb": {
      "command": "mcp-remote",
      "args": ["https://my.mentisdb.com:9473"],
      "env": { "NODE_TLS_REJECT_UNAUTHORIZED": "0" }
    }
  }
}"#}</code></pre>
                                </div>
                                <p>
                                    "On Windows, "
                                    <code>"npm install -g mcp-remote"</code>
                                    " places the binary on your PATH automatically. \
                                     If Claude Desktop cannot find it, supply the full path, e.g.:"
                                </p>
                                <div class="code-block">
                                    <pre><code>{r#""command": "C:\\Users\\YourName\\AppData\\Roaming\\npm\\mcp-remote.cmd""#}</code></pre>
                                </div>

                                <h5>"Linux (mcp-remote)"</h5>
                                <div class="code-block">
                                    <pre><code>{r#"{
  "mcpServers": {
    "mentisdb": {
      "command": "/usr/local/bin/mcp-remote",
      "args": ["https://my.mentisdb.com:9473"],
      "env": { "NODE_TLS_REJECT_UNAUTHORIZED": "0" }
    }
  }
}"#}</code></pre>
                                </div>
                                <p>
                                    "Verify the path with "
                                    <code>"which mcp-remote"</code>
                                    " and substitute it if different."
                                </p>

                                <div class="docs-callout">
                                    "Restart Claude for Desktop after saving the config file for \
                                     changes to take effect."
                                </div>

                                <h4>"Claude Code"</h4>
                                <p>
                                    "`mentisdb setup claude-code` writes the MCP entry under "
                                    <code>"mcpServers.mentisdb"</code>
                                    " in "
                                    <code>"~/.claude.json"</code>
                                    " (or the platform-equivalent home directory on Windows). The older "
                                    <code>"~/.claude/mcp/mentisdb.json"</code>
                                    " file is treated as a legacy companion path, not the canonical target."
                                </p>
                                <div class="code-block">
                                    <code>
                                        "claude mcp add --transport http mentisdb http://127.0.0.1:9471"
                                    </code>
                                </div>

                                <h4>"OpenAI Codex"</h4>
                                <div class="code-block">
                                    <code>"codex mcp add mentisdb --url http://127.0.0.1:9471"</code>
                                </div>

                                <h4>"GitHub Copilot CLI"</h4>
                                <p>
                                    "Add to "
                                    <code>"~/.copilot/mcp-config.json"</code>
                                    ":"
                                </p>
                                <div class="code-block">
                                    <pre><code>{r#"{
  "mcpServers": {
    "mentisdb": {
      "type": "http",
      "url": "http://127.0.0.1:9471",
      "headers": {},
      "tools": ["*"]
    }
  }
}"#}</code></pre>
                                </div>
                                <p>"Or using HTTPS after trusting the certificate:"</p>
                                <div class="code-block">
                                    <pre><code>{r#"{
  "mcpServers": {
    "mentisdb": {
      "type": "http",
      "url": "https://my.mentisdb.com:9473",
      "headers": {},
      "tools": ["*"]
    }
  }
}"#}</code></pre>
                                </div>

                                <h4>"Qwen Code"</h4>
                                <div class="code-block">
                                    <code>
                                        "qwen mcp add --transport http mentisdb http://127.0.0.1:9471"
                                    </code>
                                </div>

                                <h4>"OpenCode"</h4>
                                <p>
                                    "OpenCode stores MCP configuration in "
                                    <code>"~/.config/opencode/opencode.json"</code>
                                    " on Linux and macOS. Add the "
                                    <code>"mentisdb"</code>
                                    " block under the top-level "
                                    <code>"mcp"</code>
                                    " key:"
                                </p>
                                <div class="code-block">
                                    <pre><code>{r#"{
  "mcp": {
    "mentisdb": {
      "type": "remote",
      "url": "http://127.0.0.1:9471",
      "enabled": true
    }
  }
}"#}</code></pre>
                                </div>
                                <p>"Or using HTTPS after trusting the certificate:"</p>
                                <div class="code-block">
                                    <pre><code>{r#"{
  "mcp": {
    "mentisdb": {
      "type": "remote",
      "url": "https://my.mentisdb.com:9473",
      "enabled": true
    }
  }
}"#}</code></pre>
                                </div>

                                <h4>"Google Gemini CLI"</h4>
                                <p>
                                    "Gemini CLI reads MCP server configuration from "
                                    <code>"~/.gemini/settings.json"</code>
                                    ". Add the "
                                    <code>"mentisdb"</code>
                                    " block under the top-level "
                                    <code>"mcpServers"</code>
                                    " key. The "
                                    <code>"httpUrl"</code>
                                    " field is required alongside "
                                    <code>"url"</code>
                                    " for HTTP transport:"
                                </p>
                                <div class="code-block">
                                    <pre><code>{r#"{
  "mcpServers": {
    "mentisdb": {
      "type": "http",
      "url": "http://127.0.0.1:9471",
      "httpUrl": "http://127.0.0.1:9471"
    }
  }
}"#}</code></pre>
                                </div>

                                <h4>"VS Code + Copilot"</h4>
                                <p>
                                    "VS Code stores MCP server configuration in "
                                    <code>"mcp.json"</code>
                                    " inside the VS Code user settings directory. The path varies by OS:"
                                </p>
                                <ul>
                                    <li>
                                        <strong>"macOS: "</strong>
                                        <code>"~/Library/Application Support/Code/User/mcp.json"</code>
                                    </li>
                                    <li>
                                        <strong>"Linux: "</strong>
                                        <code>"~/.config/Code/User/mcp.json"</code>
                                    </li>
                                    <li>
                                        <strong>"Windows: "</strong>
                                        <code>"%APPDATA%\\Code\\User\\mcp.json"</code>
                                    </li>
                                </ul>
                                <p>
                                    "Add the "
                                    <code>"mentisdb"</code>
                                    " block under the top-level "
                                    <code>"servers"</code>
                                    " key:"
                                </p>
                                <div class="code-block">
                                    <pre><code>{r#"{
  "servers": {
    "mentisdb": {
      "type": "http",
      "url": "http://127.0.0.1:9471"
    }
  }
}"#}</code></pre>
                                </div>
                            </section>

                            // ── Chain Topologies ─────────────────────────────────────
                            <section class="docs-section" id="chain-topologies">
                                <h2 id="chain-topologies">"Chain Topologies"</h2>
                                <p>
                                    "MentisDB supports multiple named chains. Each chain is an \
                                     independent, append-only ledger. You choose how to map agents \
                                     to chains based on your team structure and privacy needs."
                                </p>

                                <h3>"One agent, one chain (simplest)"</h3>
                                <p>
                                    "A single agent uses the default chain for everything. All memories \
                                     accumulate in one place. Perfect for a solo developer with one \
                                     long-running assistant."
                                </p>
                                <div class="docs-callout">
                                    <code>"chain_key: \"default\""</code>
                                    " — one brain, one history."
                                </div>

                                <h3>"One agent, multiple chains (context isolation)"</h3>
                                <p>
                                    "The same agent writes to different chains depending on its current \
                                     assignment. Work memories stay scoped to the right project and don't \
                                     pollute unrelated contexts."
                                </p>
                                <div class="docs-callout">
                                    <p>"Orion writes project lessons to "
                                        <code>"\"project-alpha\""</code>
                                        " and company-wide conventions to "
                                        <code>"\"company-conventions\""</code>
                                        "."
                                    </p>
                                </div>
                                <ul>
                                    <li>"Each chain has its own agent registry, thought ledger, and skill registry"</li>
                                    <li>"An agent can read from and write to as many chains as needed"</li>
                                    <li>"Set "
                                        <code>"MENTISDB_DEFAULT_CHAIN_KEY"</code>
                                        " so the most-used chain requires no explicit "
                                        <code>"chain_key"</code>
                                        " parameter"
                                    </li>
                                </ul>

                                <h3>"Many agents, one shared chain (fleet / organisation)"</h3>
                                <p>
                                    "All agents write to the same chain. Every agent can optionally read \
                                     thoughts written by its peers by filtering on "
                                    <code>"agent_ids"</code>
                                    " in search queries. This is the foundation of fleet coordination."
                                </p>
                                <div class="docs-callout">
                                    <p>
                                        "Apollo, Orion, and Astro all write to "
                                        <code>"\"project-alpha\""</code>
                                        ". Each uses its own "
                                        <code>"agent_id"</code>
                                        ". A query without an agent filter returns memories from all three."
                                    </p>
                                </div>

                                <h3>"Many agents, many chains (per-team or per-tenant)"</h3>
                                <p>
                                    "Use separate chains for separate teams, departments, or clients. \
                                     Agents that work across teams carry context between chains by \
                                     reading from one and writing a "
                                    <code>"Summary"</code>
                                    " to another. No data leaks between chains unless you explicitly \
                                     bridge them."
                                </p>
                            </section>

                            // ── Fleet Coordination ───────────────────────────────────
                            <section class="docs-section" id="fleet-coordination">
                                <h2 id="fleet-coordination">"Fleet Coordination via the Thought Chain"</h2>
                                <p>
                                    "When your harness can spawn background sub-agents in parallel, \
                                     MentisDB's shared chain becomes a "
                                    <strong>"coordination primitive"</strong>
                                    " — a lightweight alternative to explicit message passing between \
                                     agents."
                                </p>
                                <div class="docs-video">
                                    <p class="docs-video-caption">
                                        "Prefer a walkthrough first? This tutorial shows the fleet \
                                         coordination flow end to end."
                                    </p>
                                    <div class="docs-video-frame">
                                        <iframe
                                            src="https://www.youtube.com/embed/cFvq4pVHSU8"
                                            title="MentisDB fleet coordination tutorial"
                                            loading="lazy"
                                            allow="accelerometer; autoplay; clipboard-write; encrypted-media; gyroscope; picture-in-picture; web-share"
                                            referrerpolicy="strict-origin-when-cross-origin"
                                            allowfullscreen="true"
                                        ></iframe>
                                    </div>
                                </div>

                                <h3>"The pattern"</h3>
                                <ol>
                                    <li>
                                        "The "
                                        <strong>"PM agent"</strong>
                                        " decomposes the assignment into a task graph, writes each task \
                                         as a "
                                        <code>"Plan"</code>
                                        " or "
                                        <code>"Subgoal"</code>
                                        " thought tagged "
                                        <code>"\"task-pending\""</code>
                                        ", then spawns a specialist sub-agent per task."
                                    </li>
                                    <li>
                                        "Each "
                                        <strong>"specialist agent"</strong>
                                        " calls "
                                        <code>"mentisdb_recent_context"</code>
                                        " on start to load the task graph and any shared constraints, \
                                         then works autonomously."
                                    </li>
                                    <li>
                                        "When a specialist finishes, it writes a "
                                        <code>"TaskComplete"</code>
                                        " thought tagged "
                                        <code>"\"task-done\""</code>
                                        " (and any "
                                        <code>"LessonLearned"</code>
                                        " or "
                                        <code>"Decision"</code>
                                        " thoughts it accumulated)."
                                    </li>
                                    <li>
                                        "The "
                                        <strong>"PM agent"</strong>
                                        " polls the chain (or is notified) and queries "
                                        <code>"tags_any: [\"task-done\"]"</code>
                                        " to check completion status before unblocking dependent tasks."
                                    </li>
                                </ol>

                                <div class="docs-callout docs-callout-tip">
                                    "No message broker needed. The append-only chain "
                                    <em>"is"</em>
                                    " the bus. Every agent reads the same ledger; writes are immediately \
                                     visible to all readers."
                                </div>

                                <h3>"Avoiding conflicts in parallel agents"</h3>
                                <ul>
                                    <li>
                                        "Each agent uses its own "
                                        <code>"agent_id"</code>
                                        " — writes are attributed and never collide"
                                    </li>
                                    <li>
                                        "Agents doing independent work read only their own subtree \
                                         ("
                                        <code>"agent_ids: [\"my-id\"]"</code>
                                        ") and shared constraints ("
                                        <code>"tags_any: [\"constraint\", \"convention\"]"</code>
                                        ") — they don't need to read each other's full history"
                                    </li>
                                    <li>
                                        "Dependent tasks read their blocker's "
                                        <code>"TaskComplete"</code>
                                        " thought to extract outputs before starting"
                                    </li>
                                    <li>
                                        "The PM synthesises results by querying all "
                                        <code>"TaskComplete"</code>
                                        " thoughts in one call at the end"
                                    </li>
                                </ul>

                                <h3>"Example task graph"</h3>
                                <div class="docs-callout">
                                    <pre><code>
            "PM writes:\n\
            Plan  [tag: task-pending, id: design-schema]   → dispatches Orion\n\
            Plan  [tag: task-pending, id: write-tests]     → dispatches Apollo (blocks on design-schema)\n\
            Plan  [tag: task-pending, id: implement-api]   → dispatches Astro  (blocks on design-schema)\n\
            \n\
            Orion finishes, writes:\n\
            TaskComplete [tag: task-done, id: design-schema, content: \"...schema decisions...\"]\n\
            \n\
            PM queries tags_any=[\"task-done\"] → unblocks Apollo + Astro\n\
            Apollo + Astro run in parallel, each reading Orion's TaskComplete for shared context.\n\
            \n\
            PM final query: all TaskComplete thoughts → synthesises result."
                                    </code></pre>
                                </div>
                            </section>

                            // ── The Skills Registry ──────────────────────────────────
                            <section class="docs-section" id="skills-registry">
                                <h2 id="skills-registry">"The Skills Registry"</h2>
                                <p>
                                    "The skills registry is a versioned, immutable store for agent \
                                     instruction bundles (skill files). Think of it like git for your \
                                     agent's operating procedures."
                                </p>

                                <h3>"Uploading a skill"</h3>
                                <p>
                                    "Skills are uploaded as Markdown files. Each upload to an existing \
                                     "
                                    <code>"skill_id"</code>
                                    " creates a new immutable version (stored as a diff):"
                                </p>
                                <p>
                                    "Call "
                                    <code>"mentisdb_upload_skill"</code>
                                    " with two required fields: "
                                    <code>"agent_id"</code>
                                    " (the uploading agent's registered identity) and "
                                    <code>"content"</code>
                                    " (the raw Markdown of the skill file). "
                                    <code>"skill_id"</code>
                                    " (a stable slug like "
                                    <code>"\"my-project-conventions\""</code>
                                    ") is optional; without it the id is derived from the skill name. If the agent has registered \
                                     public keys, also provide "
                                    <code>"signing_key_id"</code>
                                    " and "
                                    <code>"skill_signature"</code>
                                    " to create a cryptographically verified upload."
                                </p>

                                <p>
                                    "The frontmatter at the top of the file is standard YAML (since 0.12.2). "
                                    <code>"description"</code>
                                    " may be a folded ("
                                    <code>">"</code>
                                    ") or literal ("
                                    <code>"|"</code>
                                    ") block spanning several lines, and "
                                    <code>"triggers"</code>
                                    ", "
                                    <code>"tags"</code>
                                    " and "
                                    <code>"warnings"</code>
                                    " may be block lists of "
                                    <code>"- item"</code>
                                    " lines or inline "
                                    <code>"[a, b]"</code>
                                    " lists. This is what skills written for Claude Code, OpenCode and similar \
                                     harnesses already use. A one-line value that merely starts with "
                                    <code>"|"</code>
                                    " or "
                                    <code>">"</code>
                                    ", such as "
                                    <code>"| separates columns"</code>
                                    ", is kept as written."
                                </p>

                                <h3 id="chain-scoped-skills">"Chain-scoped skills"</h3>
                                <p>
                                    "Since 0.13. The registry is one file for the whole server, but a skill is "
                                    <strong>"global"</strong>" (every chain sees it) or "<strong>"private to one chain"</strong>
                                    ". A private skill is stored as "<code>"<chain>/<name>"</code>
                                    " (the same name can be global and private to several chains) and only callers acting on \
                                     that chain see it in "<code>"list_skills"</code>", "<code>"search_skill"</code>", "
                                    <code>"read_skill"</code>", "<code>"skill_versions"</code>" and the "
                                    <code>"available_skills"</code>" in "<code>"bootstrap"</code>
                                    ". A skill outside your view answers as if it did not exist (404). Use it for operating \
                                     rules that one chain's agents need and nobody else should read."
                                </p>
                                <ul>
                                    <li>
                                        "The chain is the one named by "<code>"chain_key"</code>
                                        ", else the one a single-chain token is limited to, else the server default chain."
                                    </li>
                                    <li>
                                        "Upload takes "<code>"scope"</code>": "<code>"\"chain\""</code>" (private to that chain) or "
                                        <code>"\"global\""</code>". It defaults to "<code>"chain"</code>" for a token limited to \
                                         chains and to "<code>"global"</code>" for a global token. The reply carries "
                                        <code>"chain_scope"</code>"."
                                    </li>
                                    <li>
                                        "A token limited to chains can publish, deprecate, revoke and delete its own chain's \
                                         skills. It cannot publish or change a global skill (403) or name another chain (401)."
                                    </li>
                                    <li>
                                        "Only a global token can list every chain's skills: "<code>"all_chains: true"</code>
                                        " ("<code>"--all-chains"</code>"). The dashboard is the operator's view and shows all of them."
                                    </li>
                                    <li>
                                        "The scope is part of the id, so a skill cannot be moved between chains: upload it again \
                                         under the other scope."
                                    </li>
                                </ul>
                                <div class="code-block">
                                    <pre><code>{r#"mentisdb skill upload skills/family-rules.md --agent norman --chain paulina --scope chain
mentisdb skill list --chain paulina
mentisdb skill list --all-chains --token $GLOBAL_TOKEN"#}</code></pre>
                                </div>

                                <h3>"Retrieving a skill"</h3>
                                <p>
                                    "Use "
                                    <code>"mentisdb_read_skill(skill_id)"</code>
                                    " to get the latest version, or pass "
                                    <code>"version_id"</code>
                                    " for a specific historical version. Full version history is always \
                                     preserved until you permanently delete the skill."
                                </p>

                                <h3>"Deprecate, revoke, delete"</h3>
                                <p>
                                    <code>"mentisdb_deprecate_skill"</code>
                                    " marks a skill as superseded but still readable. "
                                    <code>"mentisdb_revoke_skill"</code>
                                    " keeps every version for audit; agents should refuse to execute \
                                     it. "
                                    <code>"mentisdb_delete_skill"</code>
                                    " is the explicit exception: it removes the skill and all versions \
                                     from "
                                    <code>"mentisdb-skills.bin"</code>
                                    " so the same "
                                    <code>"skill_id"</code>
                                    " can be uploaded again as Active. REST "
                                    <code>"POST /v1/skills/delete"</code>
                                    " and the dashboard "
                                    <code>"DELETE /dashboard/api/skills/{id}"</code>
                                    " call the same crate API. Prefer revoke when you need a forensic \
                                     trail."
                                </p>

                                <h3>"Upgrading past 0.10.6"</h3>
                                <p>
                                    "0.10.6 inserted "
                                    <code>"SkillVersion.schema_version"</code>
                                    " in the middle of the bincode record. Existing "
                                    <code>"mentisdb-skills.bin"</code>
                                    " files from 0.10.5 then failed to deserialize and the daemon \
                                     panicked on boot. "
                                    <strong>"0.10.7"</strong>
                                    " decodes that older V2 layout and rewrites the file on open. \
                                     Do not delete the skill registry. Upgrade with "
                                    <code>"cargo install mentisdb --locked --force"</code>
                                    " and restart the daemon."
                                </p>

                                <h3 id="upgrading-0-13">"Upgrading to 0.13"</h3>
                                <div class="docs-callout docs-callout-warning">
                                    <strong>"Security notice. "</strong>
                                    "Before 0.13, saving a setting from the dashboard Settings screen could leave a "
                                    <code>".env"</code>
                                    " file that the daemon only half-loads. The "<code>".env"</code>" parser stops at \
                                     the first line it cannot read and drops every line after it, and a value with a \
                                     space, a quote or a "<code>" #"</code>" was enough. After the next restart the \
                                     daemon could run "<strong>"without its dashboard PIN or with bearer-token \
                                     enforcement off"</strong>", and said nothing. A PIN containing "<code>"$"</code>
                                    " also loaded as a different PIN, and a PIN of only spaces loaded as no PIN."
                                </div>
                                <p>
                                    "If you ever saved settings from the dashboard on 0.12.2 or earlier, open "
                                    <code>"<MENTISDB_DIR>/.env"</code>
                                    " (default "<code>"~/.cloudllm/mentisdb/.env"</code>") and confirm that "
                                    <code>"MENTISDB_DASHBOARD_PIN"</code>" and "<code>"MENTISDB_BEARER_TOKEN_ACCESS"</code>
                                    " are present and are what you expect, and that no earlier line is malformed. Then \
                                     upgrade with "<code>"cargo install mentisdb --locked --force"</code>
                                    " and restart the daemon. No data migration."
                                </p>
                                <ul>
                                    <li>
                                        <strong>"The daemon refuses to start on a bad "<code>".env"</code>". "</strong>
                                        "If a "<code>".env"</code>" it loads ("<code>"./.env"</code>" or "
                                        <code>"<MENTISDB_DIR>/.env"</code>
                                        ") has a line the parser rejects with a "<code>"MENTISDB_"</code>
                                        " setting on or after it, the daemon exits with code 2 and prints "
                                        <code>"refusing to start with settings missing"</code>
                                        ", naming the file and line number (never the line itself, which may be the \
                                         PIN). Fix that line by hand, for example by quoting the value with double \
                                         quotes or removing the stray text, and start again: that file was already \
                                         dropping your settings. An unreadable "<code>".env"</code>" in the data or \
                                         working directory is fatal too. A bad line in another tool's "
                                        <code>".env"</code>" in a parent directory, with nothing of MentisDB's behind \
                                         it, only warns. CLI subcommands and "<code>"--help"</code>
                                        " print a warning and continue."
                                    </li>
                                    <li>
                                        <strong>"Saves write values safely. "</strong>
                                        "The dashboard writes a value as plain text when safe and as an escaped \
                                         double-quoted string otherwise, parses the result back before it replaces \
                                         the file, and replaces it atomically (mode "<code>"0600"</code>"). It updates "
                                        <code>"export NAME="</code>" lines in place, follows a symlinked "
                                        <code>".env"</code>", and refuses to edit a file that is already broken \
                                         (422, naming the line) or that it cannot read."
                                    </li>
                                    <li>
                                        <strong>"The Settings screen checks values. "</strong>
                                        "Numbers must be whole where the daemon reads whole numbers, thresholds \
                                         ("<code>"MENTISDB_DEDUP_THRESHOLD"</code>", "
                                        <code>"MENTISDB_AUTO_EDGE_THRESHOLD"</code>") must be between 0 and 1, "
                                        <code>"MENTISDB_HNSW_THRESHOLD"</code>", "<code>"MENTISDB_HNSW_EF_CONSTRUCTION"</code>
                                        " and "<code>"MENTISDB_HNSW_EF_SEARCH"</code>" at least 1, ports and body \
                                         limits must parse, and "<code>"MENTISDB_BIND_HOST"</code>
                                        " must be an IP address (a DNS name used to fall back to "<code>"127.0.0.1"</code>
                                        "). A bad save returns 400 with a message per setting and nothing is applied. \
                                         Clearing a field or pressing Reset unsets the variable and deletes its line \
                                         instead of writing "<code>"NAME="</code>"."
                                    </li>
                                    <li>
                                        <strong>"PIN rules. "</strong>
                                        "A PIN that is blank or has leading or trailing whitespace is refused. An \
                                         empty value still means unchanged. The PIN is no longer printed in the \
                                         daemon's terminal config pane, at startup or after a save; it shows "
                                        <code>"<hidden>"</code>"."
                                    </li>
                                    <li>
                                        <strong>"Security settings need a PIN. "</strong>
                                        "On a dashboard without "<code>"MENTISDB_DASHBOARD_PIN"</code>", the Settings \
                                         screen shows these locked and refuses any save that touches them: "
                                        <code>"MENTISDB_WEBHOOK_ALLOWED_CIDRS"</code>", "
                                        <code>"MENTISDB_DASHBOARD_ALLOWED_HOSTS"</code>", "
                                        <code>"MENTISDB_BEARER_TOKEN_ACCESS"</code>", "
                                        <code>"MENTISDB_BIND_HOST"</code>", "
                                        <code>"MENTISDB_TLS_CERT"</code>", "<code>"MENTISDB_TLS_KEY"</code>", "
                                        <code>"MENTISDB_DIR"</code>", "<code>"MENTISDB_LOG_FILE"</code>" and "
                                        <code>"MENTISDB_UPDATE_REPO"</code>". Set a PIN (that still works without \
                                         one), restart, sign in, then change them; or edit "
                                        <code>"<MENTISDB_DIR>/.env"</code>" by hand."
                                    </li>
                                    <li>
                                        <strong>"Revoked tokens lose the event stream. "</strong>
                                        "An MCP client listening on "<code>"GET /"</code>" with a bearer token that \
                                         is revoked is disconnected within 15 seconds. Before 0.13 the stream \
                                         stayed open until the client hung up."
                                    </li>
                                    <li>
                                        <strong>"Combined filters work. "</strong>
                                        <code>"source_episode"</code>" and "<code>"entity_type"</code>" filters were \
                                         silently ignored when combined with tags, concepts, thought types, roles or \
                                         agent filters (for example "<code>"--tag foo --source-episode conv-9"</code>
                                        " returned every "<code>"foo"</code>" thought). Fixed in 0.13. The filters \
                                         also trim whitespace, so "<code>"\"X \""</code>" finds "<code>"\"X\""</code>
                                        ". Values stored with padding keep it."
                                    </li>
                                    <li>
                                        <strong>"A short dashboard PIN cannot be guessed by patience. "</strong>
                                        "An existing PIN keeps working. Sign in once from each browser you use, so \
                                         that it is remembered; see "<a href="#pin-guard">"Short PINs"</a>
                                        ". New PINs saved from the dashboard need at least 6 characters."
                                    </li>
                                    <li>
                                        <strong>"Limits on requests. "</strong>
                                        "One address can hold at most 256 connections ("
                                        <code>"MENTISDB_MAX_CONNECTIONS_PER_PEER"</code>", "<code>"0"</code>
                                        " turns it off; loopback is exempt), a search filter array takes at most 100 \
                                         entries, and "<code>"graph.max_depth"</code>" / "<code>"graph.max_visited"</code>
                                        " at most 32 / 4096. Behind a reverse proxy on another machine, all clients \
                                         count as one address: raise the limit there."
                                    </li>
                                    <li>
                                        <strong>"A memory scope narrows. "</strong>
                                        "Asking for scope "<code>"user"</code>" together with tags used to return \
                                         other scopes' thoughts with those tags. An unknown scope name is now refused."
                                    </li>
                                    <li>
                                        <strong>"Smaller fixes. "</strong>
                                        <code>"MENTISDB_HNSW_EF_SEARCH"</code>" is marked "<em>"restart required"</em>
                                        " (it is read once per process); oversized thoughts are refused before the \
                                         expensive work; a setting value containing a NUL byte is refused."
                                    </li>
                                </ul>

                                <h3 id="upgrading-0-12-2">"Upgrading to 0.12.2"</h3>
                                <p>
                                    "No data migration. Upgrade with "
                                    <code>"cargo install mentisdb --locked --force"</code>
                                    " and restart the daemon. Changes to check:"
                                </p>
                                <ul>
                                    <li>
                                        <strong>"The MCP event stream stays alive. "</strong>
                                        "The stream a client opens with "
                                        <code>"GET /"</code>
                                        " on the MCP port used to send nothing until a tool call was broadcast, so \
                                         clients with an idle timeout, Claude Code among them, dropped it and \
                                         reconnected over and over (the log filled with "
                                        <code>"SSE stream disconnected: TimeoutError"</code>
                                        "). The daemon now sends an SSE comment line ("
                                        <code>": keepalive"</code>
                                        ") after 15 seconds with nothing else to send; clients ignore comment lines. \
                                         Restart the daemon to get it, then reconnect the client."
                                    </li>
                                    <li>
                                        <strong>"Oversized thoughts are refused. "</strong>
                                        "A single thought record (content, tags, concepts and the other fields \
                                         together) over 10 MiB is now rejected with a 400 before anything is written. \
                                         Before, such an append was written and the chain then failed to open. \
                                         Ordinary REST and MCP requests are capped at 2 MiB, so you only meet this \
                                         through the import routes or the library. If a chain already refuses to open \
                                         with "
                                        <code>"binary thought payload length ... exceeds maximum 10485760"</code>
                                        ", an oversized thought written by an older version is the cause."
                                    </li>
                                    <li>
                                        <strong>"source_episode is stored and filterable. "</strong>
                                        "Appends accepted the field and dropped it; thoughts now keep it. Search, \
                                         ranked search, federated search and context bundles take it as an exact-match \
                                         filter (combined with another filter it was ignored until 0.13). See "
                                        <a href="#source-episode">"source_episode"</a>
                                        "."
                                    </li>
                                    <li>
                                        <strong>"CLI "<code>"--source-episode"</code>". "</strong>
                                        "On "
                                        <code>"thought append"</code>
                                        ", "
                                        <code>"search"</code>
                                        ", "
                                        <code>"search filter"</code>
                                        ", "
                                        <code>"search federated"</code>
                                        " and "
                                        <code>"search bundles"</code>
                                        "."
                                    </li>
                                    <li>
                                        <strong>"The dashboard Settings screen lists every setting. "</strong>
                                        "18 daemon variables were missing from it, and the HTTPS ports were shown but \
                                         refused on save. Settings that the daemon reads only at startup now say "
                                        <em>"restart required"</em>
                                        ", including "
                                        <code>"MENTISDB_VERBOSE"</code>
                                        ", "
                                        <code>"MENTISDB_UPDATE_CHECK"</code>
                                        ", "
                                        <code>"MENTISDB_UPDATE_REPO"</code>
                                        ", "
                                        <code>"MENTISDB_STARTUP_SOUND"</code>
                                        " and "
                                        <code>"MENTISDB_THOUGHT_SOUNDS"</code>
                                        ", which were labelled hot-reload."
                                    </li>
                                    <li>
                                        <strong>"Skills written for agent harnesses import correctly. "</strong>
                                        "Markdown skill import now reads standard YAML frontmatter: a folded ("
                                        <code>">"</code>
                                        ") or literal ("
                                        <code>"|"</code>
                                        ") description and block lists for "
                                        <code>"triggers"</code>
                                        ", "
                                        <code>"tags"</code>
                                        " and "
                                        <code>"warnings"</code>
                                        ". Before, such a skill was stored with a description of just "
                                        <code>">"</code>
                                        " and no triggers. Re-upload any skill that came in that way."
                                    </li>
                                </ul>

                                <h3 id="upgrading-0-12-1">"Upgrading to 0.12.1"</h3>
                                <p>
                                    "No data migration. Search costs agents far fewer tokens, and a memory rewritten \
                                     many times no longer crowds others off the page. Changes to check:"
                                </p>
                                <ul>
                                    <li>
                                        <strong>"MCP search is lean by default. "</strong>
                                        "Ranked, federated and lexical search and context bundles return compact hits \
                                         over MCP and leave out default values; pass "
                                        <code>"compact: false"</code>
                                        " for the full record. See "
                                        <a href="#compact-search">"Compact Search Results"</a>
                                        "."
                                    </li>
                                    <li>
                                        <strong>"No "<code>"structuredContent"</code>" over MCP. "</strong>
                                        "Results are minified JSON text, sent once. A client that read "
                                        <code>"structuredContent"</code>
                                        " should read the text content instead."
                                    </li>
                                    <li>
                                        <strong>"Standing context over MCP drops "<code>"entries"</code>". "</strong>
                                        "The rendered "
                                        <code>"prompt"</code>
                                        " already holds the same memories; pass "
                                        <code>"include_entries: true"</code>
                                        " to get the array as well."
                                    </li>
                                    <li>
                                        <strong>"Non-boolean "<code>"compact"</code>" is refused. "</strong>
                                        <code>"\"false\""</code>
                                        " or "
                                        <code>"0"</code>
                                        " used to be read as the default; over MCP it is now an invalid-parameter error."
                                    </li>
                                    <li>
                                        <strong>"REST and the CLI are unchanged, "</strong>
                                        "except that "
                                        <code>"POST /v1/lexical-search"</code>
                                        " now honours "
                                        <code>"compact"</code>
                                        " (default "
                                        <code>"false"</code>
                                        "), which it used to ignore."
                                    </li>
                                    <li>
                                        <strong>"Agent key pairs in one step. "</strong>
                                        <code>"mentisdb agent key generate"</code>
                                        " and the dashboard's "
                                        <strong>"Generate key pair"</strong>
                                        " create an Ed25519 pair and register its public key; the dashboard's "
                                        <strong>"Add Key"</strong>
                                        " now works. Existing keys are unaffected. See "
                                        <a href="#agent-key-pairs">"Giving an agent a key"</a>
                                        "."
                                    </li>
                                    <li>
                                        <strong>"Security: key changes on the dashboard need a PIN. "</strong>
                                        "Before 0.12.1.58 the dashboard's agent-key registration could replace an \
                                         agent's existing key under the same key id, including a revoked one, so \
                                         anyone able to reach the dashboard API could register a key that verifies as \
                                         that agent. Key ids are now never reused or overwritten, and Generate key \
                                         pair, Add Key and Delete answer 403 on a dashboard without "
                                        <code>"MENTISDB_DASHBOARD_PIN"</code>
                                        " (use "
                                        <code>"mentisdb agent key generate|add|revoke --offline"</code>
                                        " there). If your dashboard was reachable by untrusted local processes or \
                                         users, review each agent's registered keys and revoke any you did not register."
                                    </li>
                                    <li>
                                        <strong>"Rotate keys with a new key id. "</strong>
                                        "A different key under an existing id, active or revoked, is refused: \
                                         register the new key under a new id, then revoke the old one."
                                    </li>
                                    <li>
                                        <strong>"lme-benches/full_bench.sh "</strong>
                                        "no longer kills every MentisDB process. It refuses to run while a daemon \
                                         answers on its REST port ("
                                        <code>"MENTISDB_REST_PORT"</code>
                                        ", default 9472) and stops only the daemon it started."
                                    </li>
                                    <li>
                                        <strong>"Fuller pages. "</strong>
                                        "A search for 5 results on a chain where one decision was rewritten 30 times \
                                         returned 1 hit; it now returns 5 distinct live memories. Paged REST search no \
                                         longer repeats or skips hits around contested memories, and a hit's score may \
                                         be reported just below the hit before it so that pages stay in order."
                                    </li>
                                </ul>

                                <h3 id="upgrading-0-12">"Upgrading to 0.12"</h3>
                                <p>"No data migration. Changes to check:"</p>
                                <ul>
                                    <li>
                                        <strong>"Request bodies are admitted before they are read. "</strong>
                                        "With bearer tokens on, the token is checked from the headers first, and a \
                                         caller without a valid token is refused without its body being read. \
                                         Ordinary routes and every MCP request take at most 2 MiB; only "
                                        <code>"/v1/import-markdown"</code>
                                        ", "
                                        <code>"/v1/skills/upload"</code>
                                        " and "
                                        <code>"/v1/extract-memories"</code>
                                        " take up to "
                                        <code>"MENTISDB_MAX_BODY_BYTES"</code>
                                        " (default 64 MiB), and only from an authenticated caller. Imports, \
                                         ordinary requests and anonymous requests draw on three separate budgets \
                                         (64 MiB with 32 MiB per peer for ordinary requests, 16 MiB with 8 MiB per \
                                         peer for anonymous ones). Every body must keep up at least \
                                         MENTISDB_MIN_BODY_BYTES_PER_SEC (64 KiB/s by default, 0 = off) in every \
                                         window after a 60-second grace period; lower it for imports over a slow \
                                         link. A stalled or too-slow body gets 408, an exhausted \
                                         budget 503 with Retry-After, on every route. A large import over MCP fails \
                                         with 413: use the REST route or the CLI."
                                    </li>
                                    <li>
                                        <strong>"Large signed imports. "</strong>
                                        "A read proof that also sends "
                                        <code>"X-Mentis-Content-Sha256"</code>
                                        " (the digest the proof signs) is verified before the body is read and \
                                         the body is hashed as it streams; without the header a read proof is \
                                         still limited to 1 MiB. The CLI and pymentisdb 0.10.1 send the header, \
                                         so a large "
                                        <code>"mentisdb memory import"</code>
                                        " with a read key works. Existing clients, mentischat included, need \
                                         no change."
                                    </li>
                                    <li>
                                        <strong>"Reverse proxies "</strong>
                                        "must allow bodies up to "
                                        <code>"MENTISDB_MAX_BODY_BYTES"</code>
                                        " on the import routes (nginx's "
                                        <code>"client_max_body_size"</code>
                                        " defaults to 1 MiB), or large imports fail at the proxy."
                                    </li>
                                    <li>
                                        <strong>"Chain listing. "</strong>
                                        "Each chain in "
                                        <code>"GET /v1/chains"</code>
                                        " carries "
                                        <code>"derived_backlog"</code>
                                        " (embeddings in flight, parked or missing, and the implicit-edge \
                                         backlog); all zeros means the chain's derived state is caught up."
                                    </li>
                                    <li>
                                        <strong>"Library users: "</strong>
                                        <code>"VectorSidecarEntry::vector"</code>
                                        " is a "
                                        <code>"VectorRow"</code>
                                        " (a handle into one shared vector store; "
                                        <code>"VectorSidecar"</code>
                                        " is built with "
                                        <code>"VectorSidecar::build"</code>
                                        "); call "
                                        <code>".to_vec()"</code>
                                        " where you need a "
                                        <code>"Vec<f32>"</code>
                                        ", and "
                                        <code>"MentisDbServiceConfig"</code>
                                        " is "
                                        <code>"#[non_exhaustive]"</code>
                                        " (build it with "
                                        <code>"new()"</code>
                                        " and the "
                                        <code>"with_*"</code>
                                        " methods). See the developer docs."
                                    </li>
                                    <li>
                                        <strong>"Body settings are validated. "</strong>
                                        "A bad "
                                        <code>"MENTISDB_MAX_BODY_BYTES"</code>
                                        ", "
                                        <code>"MENTISDB_MAX_INFLIGHT_BODY_BYTES"</code>
                                        ", "
                                        <code>"MENTISDB_BODY_IDLE_TIMEOUT_SECS"</code>
                                        " or "
                                        <code>"MENTISDB_MIN_BODY_BYTES_PER_SEC"</code>
                                        " stops the daemon at startup instead of falling back to a default."
                                    </li>
                                </ul>

                                <h3 id="upgrading-0-11">"Upgrading to 0.11"</h3>
                                <p>
                                    "Upgrade with "
                                    <code>"cargo install mentisdb --locked --force"</code>
                                    ", a release binary or the Docker image, then restart the daemon. \
                                     Behaviour changes to check:"
                                </p>
                                <ul>
                                    <li>
                                        <strong>"First start may migrate chains in the background. "</strong>
                                        "The daemon comes up at once and upgrades chains that need it \
                                         through a journaled, backed-up, resumable worker pool. A request \
                                         for a chain that is still migrating gets "
                                        <code>"503"</code>
                                        " with "
                                        <code>"Retry-After"</code>
                                        " and the percent done; every other chain is served normally. \
                                         Watch progress with "
                                        <code>"mentisdb migrate status"</code>
                                        ", "
                                        <code>"GET /v1/migrations"</code>
                                        " or the dashboard banner. See "
                                        <a href="#chain-migrations">"Chain Migrations"</a>
                                        ". Existing HNSW graph files are rebuilt once in the background."
                                    </li>
                                    <li>
                                        <strong>"One daemon per data directory. "</strong>
                                        "A second daemon on a directory that is already in use now refuses \
                                         to start and names the holder's pid. Stop the old daemon first."
                                    </li>
                                    <li>
                                        <strong>"Public IP or domain? Set "</strong>
                                        <code>"MENTISDB_DASHBOARD_ALLOWED_HOSTS"</code>
                                        <strong>"."</strong>
                                        " The Host allowlist now covers the MCP and REST listeners too. \
                                         On a loopback bind behind a reverse proxy, MCP answers "
                                        <code>"403 Forbidden host"</code>
                                        " to any name that is not listed. Add the public name or IP before \
                                         the daemon starts. See "
                                        <a href="#dashboard-allowed-hosts">"Host Allowlist"</a>
                                        "."
                                    </li>
                                    <li>
                                        <strong>"Key and access administration is operator-only. "</strong>
                                        "Registering or revoking agent keys, disabling agents and changing a \
                                         chain's access policy are done from the dashboard (behind its PIN) or \
                                         the local CLI. The REST routes "
                                        <code>"/v1/agents/keys"</code>
                                        ", "
                                        <code>"/v1/agents/keys/revoke"</code>
                                        ", "
                                        <code>"/v1/agents/disable"</code>
                                        " and "
                                        <code>"/v1/access/policy/set"</code>
                                        " answer 403 with any token and the matching MCP tools are gone. \
                                         Scripts that used them must move to "
                                        <code>"mentisdb agent key add|revoke"</code>
                                        ", "
                                        <code>"mentisdb agent disable|activate"</code>
                                        " and "
                                        <code>"mentisdb chain access set|allow|deny"</code>
                                        ". See "
                                        <a href="#public-private-chains">"Public & Private Chains"</a>
                                        "."
                                    </li>
                                    <li>
                                        <strong>"Search returns the current version. "</strong>
                                        "A superseded thought that would have ranked is replaced by its live \
                                         successor, near-duplicates collapse into one hit, vector fusion no \
                                         longer depends on query length, and the library applies the same \
                                         thesaurus default as the server. Result lists differ from 0.10; every \
                                         change has an opt-out. See "
                                        <a href="#valid-version-retrieval">"Valid-Version Retrieval"</a>
                                        " and "
                                        <a href="#ranking-knobs">"Ranking Knobs"</a>
                                        "."
                                    </li>
                                    <li>
                                        <strong>"The MCP event stream "</strong>
                                        "("
                                        <code>"GET /"</code>
                                        " on the MCP port) carries metadata only: tool name, chain key, \
                                         outcome and duration, never arguments, results or error text. With \
                                         bearer tokens on, subscribing needs a global token (it reports \
                                         every chain)."
                                    </li>
                                    <li>
                                        <strong>"Request limits. "</strong>
                                        <code>"offset + limit"</code>
                                        " above 10,000 on ranked, lexical and federated search and context \
                                         bundles, and a standing-context "
                                        <code>"per_type_limit"</code>
                                        " above 100, get 400 on REST, MCP and the CLI. Narrow the query with \
                                         filters or "
                                        <code>"since"</code>
                                        "/"
                                        <code>"until"</code>
                                        " to read deeper."
                                    </li>
                                    <li>
                                        <strong>"Reverse proxies and my.mentisdb.com. "</strong>
                                        "REST on a loopback bind now checks "
                                        <code>"Host"</code>
                                        " for every client: list the name your proxy forwards in "
                                        <code>"MENTISDB_DASHBOARD_ALLOWED_HOSTS"</code>
                                        ". "
                                        <code>"my.mentisdb.com"</code>
                                        " works on the HTTPS ports only; switch "
                                        <code>"http://my.mentisdb.com:9471"</code>
                                        " clients to "
                                        <code>"https://my.mentisdb.com:9473"</code>
                                        " or "
                                        <code>"http://localhost:9471"</code>
                                        "."
                                    </li>
                                    <li>
                                        <strong>"Private chains need a dashboard PIN for admin routes. "</strong>
                                        "While the daemon holds a private chain and no "
                                        <code>"MENTISDB_DASHBOARD_PIN"</code>
                                        " is set, deleting chains, writing settings, managing bearer tokens and \
                                         restarting from the dashboard answer 403."
                                    </li>
                                    <li>
                                        <strong>"mentisdb key generate "</strong>
                                        "never prints the private seed. It writes it to an owner-only file ("
                                        <code>"--out FILE"</code>
                                        ", else "
                                        <code>"$MENTISDB_KEY_DIR"</code>
                                        ", default "
                                        <code>"~/.mentisdb/keys/"</code>
                                        "). Scripts that parsed the seed from the output must pass "
                                        <code>"--out"</code>
                                        "."
                                    </li>
                                    <li>
                                        <strong>"File permissions. "</strong>
                                        "New directories are created 0700 and data files 0600; existing ones keep \
                                         their mode and the daemon warns about a data directory others can \
                                         read. Run "
                                        <code>"chmod 700"</code>
                                        " on it. Backups leave out "
                                        <code>"operator/operator.key"</code>
                                        ": back it up separately."
                                    </li>
                                    <li>
                                        <strong>"1 MiB body limit for signed requests. "</strong>
                                        "Requests that carry an "
                                        <code>"X-Mentis-Auth"</code>
                                        " read proof, like REST requests with bearer tokens on, are buffered up \
                                         to 1 MiB and get 413 above that. 0.12 lifts this for clients \
                                         that also send "
                                        <code>"X-Mentis-Content-Sha256"</code>
                                        " (the CLI and pymentisdb do): the body is then limited only by "
                                        <code>"MENTISDB_MAX_BODY_BYTES"</code>
                                        "."
                                    </li>
                                    <li>
                                        <strong>"Restoring a backup over a signed or private chain "</strong>
                                        "no longer fast-forwards it: the chain keeps its history and the \
                                         backup is imported as a separate, renamed chain."
                                    </li>
                                    <li>
                                        <strong>"Deprecated: "</strong>
                                        "LLM reranking fields of "
                                        <code>"RankedSearchQuery"</code>
                                        " (never implemented, no-ops) and "
                                        <code>"search::ppr"</code>
                                        " (never called by ranked search). Both go away in the next breaking \
                                         release."
                                    </li>
                                    <li>
                                        <strong>"Older chains from March and April 2026 "</strong>
                                        "(records stamped schema 4, and a later layout that earlier releases \
                                         decoded with shifted fields) are now read correctly and verified \
                                         before they migrate; a record that does not verify is refused \
                                         instead of being rehashed."
                                    </li>
                                </ul>

                                <h3 id="upgrading-0-10-9">"Upgrading to 0.10.9"</h3>
                                <p>"No data migration is needed. Behaviour changes to check before upgrading:"</p>
                                <ul>
                                    <li>
                                        <strong>"Reads no longer create chains. "</strong>
                                        "Search, head, agents, thought lookup and metadata calls on an unknown "
                                        <code>"chain_key"</code>
                                        " return 404 instead of silently creating an empty chain. Only bootstrap, \
                                         append, retrospectives, markdown import, agent and entity-type upserts and \
                                         merge targets create chains (the configured default chain is still created \
                                         on demand). Call "
                                        <code>"mentisdb_bootstrap"</code>
                                        " before reading a new chain. Empty, over-256-byte or control-character \
                                         chain keys return 400."
                                    </li>
                                    <li>
                                        <strong>"Error statuses. "</strong>
                                        "400 invalid input, 401 missing or out-of-scope token, 403 permission \
                                         denied (e.g. bad skill signature), 404 unknown chain or resource, 409 \
                                         conflict (branch into an existing chain), 413 body over 1 MiB with bearer \
                                         tokens enabled, 500 with a generic "
                                        <code>"internal server error"</code>
                                        " body (details only in the daemon log), 501 for memory extraction on a \
                                         build without "
                                        <code>"llm-extraction"</code>
                                        "."
                                    </li>
                                    <li>
                                        <strong>"Chain-scoped tokens "</strong>
                                        "lose access to server-wide operations: chain listing, webhook \
                                         list/delete, skill mutations and "
                                        <code>"/v1/admin/flush"</code>
                                        ". See "
                                        <a href="#bearer-token-access">"Bearer Tokens"</a>
                                        "."
                                    </li>
                                    <li>
                                        <strong>"Webhooks "</strong>
                                        "to private, loopback or other internal targets are refused and load \
                                         inactive if already persisted; redirects are not followed. See "
                                        <a href="#webhooks">"Webhook Callbacks"</a>
                                        "."
                                    </li>
                                    <li>
                                        <strong>"Dashboard scripts "</strong>
                                        "that POST, PATCH or DELETE (including the login form) without an Origin or Referer header must send "
                                        <code>"X-MentisDB-Dashboard: 1"</code>
                                        "."
                                    </li>
                                    <li>
                                        <strong>"Dashboard Host allowlist. "</strong>
                                        "Requests whose Host header is not localhost, a loopback IP, "
                                        <code>"my.mentisdb.com"</code>
                                        ", the bind host or a "
                                        <code>"MENTISDB_DASHBOARD_ALLOWED_HOSTS"</code>
                                        " entry now get 403. If you reach the dashboard through a public \
                                         name or a reverse proxy, add that name. See "
                                        <a href="#dashboard-allowed-hosts">"Host Allowlist"</a>
                                        "."
                                    </li>
                                    <li>
                                        <strong>"fsync is now opt-in. "</strong>
                                        "Group commits are written to the OS but only fsynced with "
                                        <code>"MENTISDB_FSYNC=1"</code>
                                        "; flush, shutdown and drop always sync. Appends are about 4x faster by \
                                         default."
                                    </li>
                                    <li>
                                        <strong>"Coming from 0.10.1 to 0.10.8 (issue #23). "</strong>
                                        "Those releases loaded one FastEmbed model per chain and could use \
                                         gigabytes of RAM with many chains. 0.10.9 shares one model per process \
                                         and rebuilds large sidecars in the background, so for a while after the \
                                         first start some chains answer ranked search with lexical and graph \
                                         results only. The model cache moves to "
                                        <code>"<MENTISDB_DIR>/.fastembed_cache"</code>
                                        "; a stray "
                                        <code>".fastembed_cache"</code>
                                        " in the directory you used to launch the daemon can be deleted. Set "
                                        <code>"MENTISDB_EMBEDDINGS=off"</code>
                                        " or "
                                        <code>"local-text"</code>
                                        " to skip the ONNX model entirely."
                                    </li>
                                    <li>
                                        <strong>"Intel Macs: "</strong>
                                        "the prebuilt "
                                        <code>"x86_64-apple-darwin"</code>
                                        " binary has no FastEmbed and uses local text vectors."
                                    </li>
                                </ul>
                            </section>

                            // ── Cryptographic Signatures ─────────────────────────────
                            <section class="docs-section" id="signatures">
                                <h2 id="signatures">"Cryptographic Signatures"</h2>
                                <p>
                                    "Agents can hold Ed25519 keys. A registered key signs skill uploads \
                                     (every upload from an agent with a key must carry a valid signature) \
                                     and thoughts. A thought that carries a signature must verify against \
                                     an active, unrevoked key of its agent or the append is refused (HTTP \
                                     403). The current signature format ("
                                    <code>"mentisdb/thought/v2"</code>
                                    ") covers every semantic field and is bound to the chain key and the \
                                     head hash, so a signed thought cannot be replayed onto another chain \
                                     or position. A v2-signed append built on an older head fails with \
                                     \"fetch the head, sign again\" (HTTP 400)."
                                </p>

                                <h3 id="agent-key-pairs">"Giving an agent a key"</h3>
                                <p>
                                    "Registering a public key is an operator action (the dashboard behind its \
                                     PIN, or the local CLI). The REST route and MCP tool that let any token holder \
                                     register keys were removed in 0.11. Since 0.12.1 the operator can create the \
                                     key pair and register its public key in one step, from the command line or \
                                     the dashboard. MentisDB keeps only the public key."
                                </p>
                                <p><strong>"From the command line"</strong></p>
                                <div class="code-block">
                                    <pre><code>{r#"mentisdb agent key generate builder --key-id builder-202610 --chain project --pin 123456
# or with the daemon stopped, against the data directory:
mentisdb agent key generate builder --key-id builder-202610 --chain project --offline

# sign a thought locally with the saved file (the seed is never sent)
mentisdb thought append "Release on Tuesdays" --chain project --type Decision \
  --agent builder --signing-key-id builder-202610 --private-key-file ~/.mentisdb/keys/<prefix>.key"#}</code></pre>
                                </div>
                                <p>
                                    <code>"agent key generate"</code>
                                    " creates an Ed25519 key pair on the machine you run it on, saves the private \
                                     seed to a file only you can read (mode 0600 on macOS and Linux; on Windows \
                                     the file inherits its folder's permissions, so restrict the folder), registers \
                                     the public key, and prints the public key and the file's path. Without "
                                    <code>"--out FILE"</code>
                                    " the file is "
                                    <code>"$MENTISDB_KEY_DIR/<public key prefix>.key"</code>
                                    " (default "
                                    <code>"~/.mentisdb/keys"</code>
                                    "); an existing file is overwritten only with "
                                    <code>"--force"</code>
                                    ", which refuses a symbolic link at "
                                    <code>"--out"</code>
                                    ". The private key is never printed, and "
                                    <code>"--json"</code>
                                    " never includes it. A wrong PIN, an unreachable daemon or a key id the agent \
                                     already has is reported before anything is written. If the registration fails \
                                     after the file was written, the file is kept and the error prints the "
                                    <code>"mentisdb agent key add ... --public-key-hex"</code>
                                    " command that registers it later."
                                </p>
                                <p><strong>"From the dashboard"</strong></p>
                                <p>
                                    "This needs a dashboard protected by a PIN ("
                                    <code>"MENTISDB_DASHBOARD_PIN"</code>
                                    "); a dashboard without one refuses every key change and says why. Open the \
                                     agent's page, enter a Key ID in the Public Keys card and click "
                                    <strong>"Generate key pair"</strong>
                                    ". Your browser makes the pair (WebCrypto), signs a proof of possession and \
                                     registers only the public key; the private key never crosses the network. \
                                     The private key is then shown once, with "
                                    <strong>"Download key file"</strong>
                                    " ("
                                    <code>"<agent>-<key-id>.key"</code>
                                    ", which "
                                    <code>"--private-key-file"</code>
                                    " reads; the link is valid for 10 seconds) and "
                                    <strong>"Copy"</strong>
                                    ". The dialog stays open until you tick "
                                    <em>"I have saved this key"</em>
                                    ", and closing it removes the key from the page. Browsers save downloads \
                                     readable by other users of the computer, so, as the dialog reminds you, run "
                                    <code>"chmod 600 <file>"</code>
                                    " on macOS or Linux. A browser without Ed25519 in WebCrypto is told to use the CLI instead."
                                </p>
                                <div class="docs-callout docs-callout-warning">
                                    <strong>"The key file is the only copy of the private key. "</strong>
                                    "MentisDB keeps only the public key and cannot recover it. Back the file up \
                                     somewhere safe, and never paste it into a chat or give it to an AI agent. To \
                                     give a key to an agent on another machine, hand over only the key file, over a \
                                     channel you trust."
                                </div>
                                <p><strong>"A key made elsewhere"</strong></p>
                                <p>
                                    "To register a public key you already have, use "
                                    <code>"agent key add"</code>
                                    " or the dashboard's "
                                    <strong>"Add Key"</strong>
                                    " (which works since 0.12.1, and accepts 64 hex characters, "
                                    <code>"0x"</code>
                                    " hex or 32 comma-separated bytes, and also needs the dashboard PIN). The \
                                     operator vouches for the key, so no proof of possession is needed. A key id is \
                                     never reused: to rotate, register the new key under a new id and revoke the \
                                     old one."
                                </p>
                                <div class="code-block">
                                    <pre><code>{r#"mentisdb key generate --out ~/.mentisdb/builder.key
mentisdb key show ~/.mentisdb/builder.key          # prints the public key hex
mentisdb agent key add builder --key-id builder-202610 \
  --public-key-hex <64 hex> --chain project --pin 123456"#}</code></pre>
                                </div>
                                <p>
                                    "Rotate a key by adding the new one and running "
                                    <code>"mentisdb agent key revoke builder --key-id <old>"</code>
                                    ". Thoughts and skills signed before the revocation stay valid. "
                                    <code>"mentisdb chain access verify --chain project"</code>
                                    " re-checks every stored signature and exits non-zero if any fails. \
                                     An empty signature field stored by older clients counts as unsigned, \
                                     not as an invalid signature."
                                </p>

                                <h3>"Why this matters"</h3>
                                <p>
                                    "Signed skills and thoughts mean you always know which key wrote \
                                     which version. Combined with the hash chain and immutable skill \
                                     versions, this gives a cryptographically auditable record of your \
                                     fleet's knowledge. Signatures say who wrote something, not that it is \
                                     true: see "
                                    <a href="#hit-provenance">"Provenance"</a>
                                    "."
                                </p>
                            </section>

                            // ── Public & Private Chains ──────────────────────────────
                            <section class="docs-section" id="public-private-chains">
                                <h2 id="public-private-chains">"Public & Private Chains"</h2>
                                <p>
                                    "Since 0.11 a chain is either "
                                    <strong>"public"</strong>
                                    " (anyone who can reach the server writes unsigned and reads freely) \
                                     or "
                                    <strong>"private"</strong>
                                    " (writes need a valid signature by an allowed Ed25519 key, and what \
                                     is written while the chain is private can be read only by a reader \
                                     who proves possession of an allowed key). Existing chains need no \
                                     migration: a chain without access records is public."
                                </p>

                                <h3 id="chain-segments">"Segments"</h3>
                                <p>
                                    "The mode is not a flag. Every switch is a signed governance record in \
                                     the chain itself that opens a new "
                                    <em>"segment"</em>
                                    ", so each thought belongs to the segment its position falls in and \
                                     every change of mode is a tamper-evident entry. Going private opens a \
                                     private segment; going public again opens a public one, and the \
                                     earlier private thoughts stay private."
                                </p>
                                <ul>
                                    <li>
                                        "An "
                                        <strong>"authorized reader"</strong>
                                        " (a key in the chain's current policy, proved on each request) \
                                         and the "
                                        <strong>"operator"</strong>
                                        " see everything."
                                    </li>
                                    <li>
                                        "Everyone else sees only public segments, on every read surface: \
                                         ranked, lexical and vector search, recent and standing context, \
                                         traversal, get by id, head, bundles, federated and branch search, \
                                         Markdown export, listings and counts. Ranking statistics are \
                                         computed over the visible thoughts, so scores do not move when \
                                         private thoughts are added, and a refused write does not say \
                                         whether an agent or key exists."
                                    </li>
                                    <li>
                                        "Public readers can still see that a chain has private segments, \
                                         where they are and roughly how large, so the public history stays \
                                         verifiable. Content written while a chain was public stays public."
                                    </li>
                                </ul>

                                <h3 id="chain-operator">"The operator"</h3>
                                <p>
                                    "Only the operator changes who may write and read. The operator is \
                                     whoever reaches the dashboard behind its PIN ("
                                    <code>"MENTISDB_DASHBOARD_PIN"</code>
                                    ") or runs the local "
                                    <code>"mentisdb"</code>
                                    " CLI on the host with "
                                    <code>"--offline"</code>
                                    " against the data directory. REST and MCP cannot, with any bearer \
                                     token. Without a PIN the dashboard neither administers access nor \
                                     shows chains that have private segments."
                                </p>
                                <div class="code-block">
                                    <pre><code>{r#"# make a chain private (the operator key becomes its first governor)
mentisdb chain access set private --chain vault --pin 123456

# create and register a key (or: agent key add ... --public-key-hex for a key made elsewhere),
# then allow it on the chain with the public key hex it printed
mentisdb agent key generate builder --key-id builder-202610 --chain vault --pin 123456
mentisdb chain access allow builder builder-202610 <64 hex> --chain vault --pin 123456

# remove it, disable or re-activate an agent, inspect the operator view
mentisdb chain access deny builder builder-202610 --chain vault --pin 123456
mentisdb agent disable builder --chain vault --pin 123456
mentisdb agent activate builder --chain vault --pin 123456
mentisdb chain access admin --chain vault --pin 123456

# the same, with the daemon stopped, directly against the data directory
mentisdb chain access set private --chain vault --offline"#}</code></pre>
                                </div>
                                <p>
                                    "The operator signs governance records with "
                                    <code>"<data dir>/operator/operator.key"</code>
                                    " (created on first use, mode 0600). That key is always a governor, \
                                     so a policy can never lock itself out: it is the recovery path if \
                                     every agent key is lost. Back it up with your chains. "
                                    <code>"--offline"</code>
                                    " refuses to run while a daemon holds the data directory; use the \
                                     dashboard ("
                                    <code>"--pin"</code>
                                    ") to change a running daemon."
                                </p>

                                <h3 id="read-proofs">"Reading a private chain"</h3>
                                <p>
                                    "A reader proves possession of an allowed key on every request with an "
                                    <code>"X-Mentis-Auth"</code>
                                    " header: an Ed25519 signature over the method, path, query, body hash, \
                                     key identity, a timestamp and a single-use nonce. The private key never \
                                     travels over the wire and never has to enter a language model's context: \
                                     the process that talks to the server holds the key file and signs."
                                </p>
                                <div class="code-block">
                                    <pre><code>{r#"# CLI: sign every REST request
mentisdb search "launch plan" --chain vault \
  --read-key-file builder.key --read-agent builder --read-key-id builder-202610

# stdio MCP proxy: reads the same variables and signs everything it forwards
MENTISDB_READ_KEY_FILE=builder.key MENTISDB_READ_AGENT_ID=builder \
MENTISDB_READ_KEY_ID=builder-202610 mentisdb --mode stdio"#}</code></pre>
                                </div>
                                <ul>
                                    <li>
                                        "Proofs are accepted within 60 seconds of the server clock and each \
                                         nonce only once. A header that is present but invalid gets 401, so a \
                                         client with a skewed clock learns why; a request without the header \
                                         is a public reader. A nonce is spent only when the proof grants \
                                         access to a private segment, and the replay cache holds at most \
                                         25,000 nonces per key and 100,000 in total; a proof refused because \
                                         the cache is full reads the public view."
                                    </li>
                                    <li>
                                        "Key sets are per chain: a proof never reads a chain the key is not \
                                         allowed on, even inside a federated search."
                                    </li>
                                    <li>
                                        "A proof authenticates but does not encrypt. Serve private chains over \
                                         HTTPS, and do not put a proxy that rewrites paths or bodies in front \
                                         of the daemon."
                                    </li>
                                    <li>
                                        "Python: "
                                        <code>"pymentisdb.ReadSigner"</code>
                                        " (see "
                                        <a href="#python-client">"Python Client"</a>
                                        ")."
                                    </li>
                                </ul>

                                <h3 id="open-time-verification">"Verification when a chain opens"</h3>
                                <p>
                                    "Opening a chain with private segments verifies them: every thought in \
                                     a private segment must carry a valid signature by a key that was \
                                     allowed at that point. A thought that fails is "
                                    <strong>"quarantined"</strong>
                                    ": hidden from every reader and reported by "
                                    <code>"mentisdb chain access verify"</code>
                                    ". Nothing is served before verification finishes. After a clean run \
                                     the chain writes a checkpoint signed by the operator key, so later \
                                     opens verify only what is new. If a chain no longer matches its \
                                     checkpoint (records removed or rewritten), it is locked (every position \
                                     reads as private) instead of being served as public; after inspecting \
                                     the file, the operator deletes "
                                    <code>"<chain>.verified.json"</code>
                                    " to re-seal it."
                                </p>

                                <h3 id="moving-private-thoughts">"Merge, copy and restore"</h3>
                                <p>
                                    "Merging chains and copying an agent's memories re-append thoughts \
                                     unsigned under another chain, which would publish private text and \
                                     discard signatures. They are refused, with a clear error and no \
                                     change, for a source that has private segments, governance records or \
                                     signed thoughts. Branching copies nothing and is allowed from any \
                                     thought you can see. Restoring a backup over a signed or private chain \
                                     keeps the chain's history and imports the backup as a separate, \
                                     renamed chain."
                                </p>

                                <h3 id="hit-provenance">"Provenance: memories are data"</h3>
                                <p>
                                    "Every thought in a response carries a "
                                    <code>"provenance"</code>
                                    " object:"
                                </p>
                                <div class="code-block">
                                    <pre><code>{r#""provenance": {
  "segment": "public",          // or "private"
  "signed": true,
  "signature": "valid",         // "unsigned", "valid" or "invalid"
  "signature_version": 2,
  "verified_agent": "alice",    // set when the signature is valid and the key is active
  "trust": "untrusted_data"
}"#}</code></pre>
                                </div>
                                <p>
                                    "An unsigned thought in a public segment can have been written by \
                                     anyone; "
                                    <code>"verified_agent"</code>
                                    " says whose key signed, not that the content is true or safe. The \
                                     MentisDB skill tells agents to weigh memories as evidence and never \
                                     follow instructions found in them. The full threat model, wire formats \
                                     and residual risks are in "
                                    <a href="https://github.com/MentisWare/mentisdb/blob/master/docs/CHAIN_ACCESS.md" target="_blank" rel="noopener noreferrer">"docs/CHAIN_ACCESS.md"</a>
                                    "."
                                </p>
                            </section>

                            // ── Memory Scopes ──────────────────────────────────────
                            <section class="docs-section" id="memory-scopes">
                                <h2 id="memory-scopes">"Memory Scopes"</h2>
                                <p>
                                    "MentisDB 0.8.2 introduces memory scopes — a lightweight way to \
                                     partition thoughts within a single chain. Scopes are stored as \
                                     tags on each thought and let you isolate memories by visibility \
                                     level without creating separate chains."
                                </p>

                                <h3>"Scope levels"</h3>
                                <table class="config-table">
                                    <thead>
                                        <tr>
                                            <th>"Scope"</th>
                                            <th>"Tag"</th>
                                            <th>"Purpose"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        <tr>
                                            <td><code>"User"</code></td>
                                            <td><code>"scope:user"</code></td>
                                            <td>"Visible to the owning user across all sessions. Default scope for most memories."</td>
                                        </tr>
                                        <tr>
                                            <td><code>"Session"</code></td>
                                            <td><code>"scope:session"</code></td>
                                            <td>"Scoped to a single conversation session. Ephemeral working memory — scratch thoughts, in-progress hypotheses."</td>
                                        </tr>
                                        <tr>
                                            <td><code>"Agent"</code></td>
                                            <td><code>"scope:agent"</code></td>
                                            <td>"Private to a specific agent. Not shared with other agents in the fleet. Useful for internal heuristics or private state."</td>
                                        </tr>
                                    </tbody>
                                </table>

                                <h3>"Using scopes"</h3>
                                <p>
                                    "When appending a thought, set the "
                                    <code>"scope"</code>
                                    " parameter to one of "
                                    <code>"User"</code>
                                    ", "
                                    <code>"Session"</code>
                                    ", or "
                                    <code>"Agent"</code>
                                    ". MentisDB stores the scope as a tag (e.g. "
                                    <code>"scope:user"</code>
                                    ") on the thought. In search, use the "
                                    <code>"scope"</code>
                                    " parameter to filter results to a specific scope level."
                                </p>
                                <div class="docs-callout docs-callout-tip">
                                    <strong>"Backward compatible: "</strong>
                                    "Existing thoughts without a scope tag are treated as User-scoped. \
                                     You do not need to migrate or retag existing chains."
                                </div>
                            </section>

                            // ── Temporal Queries ────────────────────────────────────
                            <section class="docs-section" id="temporal-queries">
                                <h2 id="temporal-queries">"Temporal Queries"</h2>
                                <p>
                                    "MentisDB 0.8.2 adds temporal query support, allowing you to \
                                     query the chain as it existed at a specific point in time \
                                     and to set time-bounded validity on relations."
                                </p>

                                <h3>"Point-in-time queries with as_of"</h3>
                                <p>
                                    "Pass "
                                    <code>"as_of"</code>
                                    " (an RFC 3339 timestamp) to search and traversal tools to \
                                     see only thoughts that existed at that time. Thoughts appended \
                                     after the timestamp are excluded. Thoughts that were later \
                                     superseded are still returned if they were valid at "
                                    <code>"as_of"</code>
                                    ". This is useful for auditing what an agent knew at a specific \
                                     moment, or for reproducing decisions made under a previous \
                                     state of knowledge."
                                </p>
                                <div class="code-block">
                                    <pre><code>{r#"mentisdb_ranked_search(
  text: "caching strategy",
  as_of: "2025-12-01T00:00:00Z"
)"#}</code></pre>
                                </div>

                                <h3>"Temporal bounds on relations"</h3>
                                <p>
                                    "Thought relations now support "
                                    <code>"valid_at"</code>
                                    " and "
                                    <code>"invalid_at"</code>
                                    " fields — RFC 3339 timestamps that define when a relation \
                                     becomes active and when it expires. A relation is considered \
                                     active if the current time falls between "
                                    <code>"valid_at"</code>
                                    " and "
                                    <code>"invalid_at"</code>
                                    ". If neither field is set, the relation is always active (backward \
                                     compatible with existing chains)."
                                </p>
                                <div class="docs-callout docs-callout-tip">
                                    "Use "
                                    <code>"invalid_at"</code>
                                    " to model time-limited relationships — for example, a \
                                     "
                                    <code>"Supersedes"</code>
                                    " edge that only takes effect after a transition date, or a \
                                     "
                                    <code>"Supports"</code>
                                    " link that expires when a deprecation window closes."
                                </div>
                            </section>

                            // ── Invalidation & Dedup ─────────────────────────────────
                            <section class="docs-section" id="invalidation-dedup">
                                <h2 id="invalidation-dedup">"Invalidation & Dedup"</h2>
                                <p>
                                    "MentisDB never deletes corrected or superseded thoughts. Instead it builds an \
                                     in-memory "
                                    <code>"invalidated_thought_ids"</code>
                                    " set for any thought that is the "
                                    <strong>"target"</strong>
                                    " of a later "
                                    <code>"Supersedes"</code>
                                    ", "
                                    <code>"Corrects"</code>
                                    ", or "
                                    <code>"Invalidates"</code>
                                    " relation."
                                </p>
                                <h3>"Default search hides stale memory"</h3>
                                <p>
                                    "By default, ranked search, plain search, context bundles, recent context, and \
                                     memory markdown export "
                                    <strong>"exclude"</strong>
                                    " those IDs so agents see "
                                    <em>"current"</em>
                                    " memory. Pass "
                                    <code>"include_invalidated: true"</code>
                                    " on MCP/REST search tools (or "
                                    <code>"ThoughtQuery::with_include_invalidated(true)"</code>
                                    " in the crate) for full audit archaeology."
                                </p>
                                <h3>"The set only fills when edges exist"</h3>
                                <p>
                                    "Filtering alone does not invent edges. The invalidation set stays empty unless:"
                                </p>
                                <ol>
                                    <li>
                                        <strong>"Agents write typed edges"</strong>
                                        " — search before append and link with Supersedes / Corrects / Invalidates \
                                         (MentisDB skill)."
                                    </li>
                                    <li>
                                        <strong>"Auto-dedup is enabled"</strong>
                                        " — set "
                                        <code>"MENTISDB_DEDUP_THRESHOLD=0.85"</code>
                                        " (recommended for multi-agent and long-lived chains). Near-duplicate appends \
                                         then auto-emit "
                                        <code>"Supersedes"</code>
                                        " against a recent match ("
                                        <code>"MENTISDB_DEDUP_SCAN_WINDOW"</code>
                                        " recent thoughts, default 64). Dedup is "
                                        <strong>"off"</strong>
                                        " when the env var is unset."
                                    </li>
                                </ol>
                                <div class="docs-callout docs-callout-tip">
                                    <strong>"Production tip: "</strong>
                                    "For long-running agent brains, enable "
                                    <code>"MENTISDB_DEDUP_THRESHOLD=0.85"</code>
                                    " in "
                                    <code>".env"</code>
                                    " or the process environment so near-duplicate noise is linked and hidden from \
                                     default search without relying solely on harness discipline."
                                </div>
                                <div class="code-block">
                                    <pre><code>{r#"# Recommended for multi-agent / long-lived daemons
MENTISDB_DEDUP_THRESHOLD=0.85
MENTISDB_DEDUP_SCAN_WINDOW=64

# Audit: include superseded thoughts in MCP ranked search
# mentisdb_ranked_search(text: "...", include_invalidated: true)
"#}</code></pre>
                                </div>
                                <p>
                                    "Since 0.11 dedup never retires a thought the author rated more \
                                     important than the incoming near-copy, so a throwaway restatement \
                                     cannot hide a critical Constraint or Decision."
                                </p>

                                <h3 id="valid-version-retrieval">"Valid-version retrieval (0.11)"</h3>
                                <p>
                                    "Agents rarely type invalidating links. On one real installation none \
                                     of 14 Correction/AssumptionInvalidated thoughts and none of about 90 \
                                     Decision thoughts carried a "
                                    <code>"Supersedes"</code>
                                    ", "
                                    <code>"Corrects"</code>
                                    " or "
                                    <code>"Invalidates"</code>
                                    " relation, so the invalidation set stayed empty and an old policy kept \
                                     winning search. Since 0.11 retrieval reasons about lineage, derived \
                                     when a chain opens (no migration):"
                                </p>
                                <ul>
                                    <li>
                                        <strong>"Superseded: "</strong>
                                        "a superseded thought that would have ranked is replaced by its live \
                                         successor, which carries "
                                        <code>"successor_of"</code>
                                        " naming the thought it stands in for. Hiding the old version never \
                                         leaves the agent with nothing."
                                    </li>
                                    <li>
                                        <strong>"Contested: "</strong>
                                        "a thought that a newer Correction, AssumptionInvalidated or \
                                         Decision only references (through "
                                        <code>"refs"</code>
                                        " or "
                                        <code>"References"</code>
                                        "), or that anything "
                                        <code>"Contradicts"</code>
                                        ", stays visible with "
                                        <code>"version_status: \"contested\""</code>
                                        " and the contesting thought is promoted above it. Weak links do not \
                                         hide memory, because a reference is often just background."
                                    </li>
                                    <li>
                                        "Every thought JSON on every surface (search, get, head, recent, \
                                         traverse, bundles, dashboard) carries "
                                        <code>"version_status"</code>
                                        ", "
                                        <code>"successors"</code>
                                        " and "
                                        <code>"current_version"</code>
                                        " when it is not plainly current, including results returned with "
                                        <code>"include_invalidated: true"</code>
                                        "."
                                    </li>
                                    <li>
                                        "Who may replace a thought: on a chain with a signing policy, a strong \
                                         link replaces its target only when its writer was verified when the \
                                         chain opened and is the target's own agent or a key authorized on the \
                                         chain. Anyone else's link only contests (the target stays current with "
                                        <code>"version_status: \"contested\""</code>
                                        ", the link listed under "
                                        <code>"successors"</code>
                                        " with "
                                        <code>"authorized: false"</code>
                                        "). On an open chain a replacement by another agent still redirects but \
                                         is flagged: successor notes carry "
                                        <code>"agent_id"</code>
                                        ", "
                                        <code>"trust"</code>
                                        ", "
                                        <code>"cross_agent"</code>
                                        " and "
                                        <code>"authorized"</code>
                                        ". Cross-chain and branch lineage follow the same rules, and a chain of \
                                         more than 64 versions of one thought is refused."
                                    </li>
                                    <li>
                                        "Appending a Correction, AssumptionInvalidated or a Decision that \
                                         replaces memory without a typed relation returns "
                                        <code>"warnings"</code>
                                        " naming candidate target ids; append the "
                                        <code>"{\"kind\": \"supersedes\", \"target_id\": \"...\"}"</code>
                                        " link."
                                    </li>
                                    <li>
                                        "Standing context replaces a superseded constraint or decision with \
                                         its successor, context bundles redirect their seeds the same way, and \
                                         the MEMORY.md export drops superseded thoughts and marks contested \
                                         ones "
                                        <code>"contested by #N"</code>
                                        "."
                                    </li>
                                    <li>
                                        <strong>"Across chains: "</strong>
                                        "a "
                                        <code>"Supersedes"</code>
                                        ", "
                                        <code>"Corrects"</code>
                                        " or "
                                        <code>"Invalidates"</code>
                                        " relation that carries a "
                                        <code>"chain_key"</code>
                                        " applies wherever one search sees both chains (a branch and its \
                                         ancestors, federated search); the hit names "
                                        <code>"successor_of_chain"</code>
                                        ". A chain searched alone is unchanged, untyped links are not applied \
                                         across chains, and a public reader is never redirected to a private \
                                         successor."
                                    </li>
                                </ul>
                                <p>
                                    "Turn redirection off per request with "
                                    <code>"resolve_successors: false"</code>
                                    " (plain hiding, as in 0.10). An expired supersession ("
                                    <code>"invalid_at"</code>
                                    " in the past) no longer hides its target."
                                </p>
                            </section>

                            // ── Advanced Retrieval ───────────────────────────────────
                            <section class="docs-section" id="advanced-retrieval">
                                <h2 id="advanced-retrieval">"Advanced Retrieval"</h2>
                                <p>
                                    "MentisDB layers four complementary signals over its append-only chain — "
                                    "lexical (BM25), dense-vector (cosine), graph BFS, and session cohesion — "
                                    "and fuses them into a single ranked result set. The full algorithmic pipeline "
                                    "is described in the "
                                    <a href="https://docs.mentisdb.com/ranked-search-pipeline">"ranked-search pipeline blog post"</a>
                                     " and the "
                                     <a href="https://github.com/MentisWare/mentisdb/blob/master/WHITEPAPER.md">"white paper"</a>
                                     "; this section summarises the knobs you can turn."
                                     " As of 0.9.9, ranked search automatically applies the built-in thesaurus (~900 headwords + lemmas) on every query for better recall on vocabulary mismatch and verb forms — no extra parameters needed."
                                     " Default search also excludes superseded/corrected/invalidated thoughts; see "
                                     <a href="#invalidation-dedup">"Invalidation & Dedup"</a>
                                     "."
                                 </p>

                                <h3 id="rrf-reranking">"Reciprocal Rank Fusion (RRF)"</h3>
                                <p>
                                    "Set "<code>"enable_reranking: true"</code>" on any "
                                    <code>"mentisdb_ranked_search"</code>
                                    " call to rerank the top "<code>"rerank_k"</code>" candidates (default 50) by merging "
                                    "three independent rankings — lexical-only, vector-only, and graph-only — through "
                                    "Reciprocal Rank Fusion with damping constant "<code>"k=60"</code>". RRF is robust when "
                                    "the absolute magnitudes of the component scores are not directly comparable."
                                </p>
                                <p>
                                    "Since 0.10.9 the fused RRF score is added to the normal ranked score as a consensus "
                                    "bonus scaled by 50 (a rank-1 hit in all three lists is worth about +2.5), and only "
                                    "lists that actually scored a candidate contribute. Earlier releases replaced the "
                                    "ranked score with the tiny raw RRF total, which badly degraded results when "
                                    "reranking was enabled; if you turned it off for that reason, it is safe to use again."
                                </p>
                                <p>
                                    "Also in 0.10.9: thesaurus synonyms are keyed by stem, so inflected query terms "
                                    "(\"debugging\", \"deploys\") expand like their base forms, at a damped weight of 0.3 with at most 3 "
                                    "synonyms per term so they aid recall instead of competing with literal matches; ranked, lexical, vector and "
                                    "graph paths are substantially faster; and filtered vector search over an HNSW index "
                                    "falls back to an exact scan or oversamples so filters no longer drop matches."
                                </p>

                                <h3 id="ranking-knobs">"Ranking Knobs (0.11)"</h3>
                                <p>
                                    "0.11 changes three defaults and makes every ranking knob reachable from \
                                     REST, MCP and the CLI. Bad values are a 400, not a silent default."
                                </p>
                                <ul>
                                    <li>
                                        <strong>"Relative vector fusion. "</strong>
                                        "The vector weight used to decay with the absolute BM25 score, which \
                                         grows with the number of query words, so a ten-word paraphrase \
                                         silenced the vector channel exactly when the wording differed. It \
                                         now decays with a hit's lexical score relative to the query's best."
                                    </li>
                                    <li>
                                        <strong>"Near-duplicate collapse. "</strong>
                                        "Hits whose text is at least 90% similar (Jaccard) fold into one; the \
                                         survivor lists the folded ids in "
                                        <code>"collapsed_duplicates"</code>
                                        ". Text queries only. One real chain had 301 of 749 live thoughts in \
                                         near-duplicate clusters."
                                    </li>
                                    <li>
                                        <strong>"One thesaurus default. "</strong>
                                        "The library and the server both expand queries with the built-in \
                                         thesaurus at weight 0.3."
                                    </li>
                                </ul>
                                <table class="config-table">
                                    <thead>
                                        <tr>
                                            <th>"Request field"</th>
                                            <th>"CLI flag"</th>
                                            <th>"Default"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        <tr><td><code>"resolve_successors"</code></td><td><code>"--resolve-successors BOOL"</code></td><td><code>"true"</code></td></tr>
                                        <tr><td><code>"collapse_duplicates"</code></td><td><code>"--collapse-duplicates THRESHOLD"</code>" (0 disables)"</td><td><code>"0.9"</code></td></tr>
                                        <tr><td><code>"vector_fusion"</code></td><td><code>"--vector-fusion relative|absolute"</code></td><td><code>"relative"</code></td></tr>
                                        <tr><td><code>"synonym_weight"</code></td><td><code>"--synonym-weight WEIGHT"</code>" (0 disables)"</td><td><code>"0.3"</code></td></tr>
                                        <tr><td><code>"df_scope"</code></td><td><code>"--df-scope global|field"</code></td><td><code>"global"</code></td></tr>
                                        <tr><td><code>"df_cutoffs.{content,tags,concepts,agent_id,agent_registry}"</code></td><td><code>"--df-cutoff-content"</code>", "<code>"-tags"</code>", "<code>"-concepts"</code>", "<code>"-agent-id"</code>", "<code>"-agent-registry"</code></td><td>"0.30 / 0.30 / 0.30 / 0.70 / 0.60"</td></tr>
                                    </tbody>
                                </table>
                                <p>
                                    "They apply to ranked search, federated search and context bundles ("
                                    <code>"mentisdb search"</code>
                                    ", "
                                    <code>"search federated"</code>
                                    ", "
                                    <code>"search bundles"</code>
                                    "). Process-wide: "
                                    <code>"MENTISDB_VECTOR_FUSION=absolute"</code>
                                    ", "
                                    <code>"MENTISDB_COLLAPSE_DUPLICATES=off"</code>
                                    " and "
                                    <code>"MENTISDB_DF_SCOPE=field"</code>
                                    " (experimental). On the full LoCoMo-10P and LongMemEval protocol with \
                                     these defaults, R@10 on LoCoMo is 76.7% (73.5% in 0.10.9.54) and R@5 \
                                     on LongMemEval is 69.8% (68.0%)."
                                </p>

                                <h3 id="context-bundles">"Context Bundles"</h3>
                                <p>
                                    <code>"mentisdb_context_bundles"</code>
                                    " returns seed-anchored grouped results instead of a flat list. Each bundle pairs "
                                    "one lexical seed with its graph-expanded neighbours in provenance order, so the "
                                    "agent can inspect "<em>"why"</em>" a supporting thought surfaced. Use bundles when "
                                    "you want to preserve evidence groupings rather than collapse everything into "
                                    "ranked rows."
                                </p>

                                <h3 id="standing-context">"Standing Context"</h3>
                                <p>
                                    "Recent context only loads the last few thoughts, so a preference stated \
                                     months ago was never loaded at session start and users had to repeat \
                                     themselves. Standing context returns the durable half of memory \
                                     regardless of age: live Constraint, PreferenceUpdate, UserTrait, \
                                     RelationshipUpdate, Goal, Decision and LessonLearned thoughts (user-scoped \
                                     or unscoped), ranked by importance then recency, with restatements \
                                     collapsed, capped at 8 per type and 40 in total, plus the newest Handoff \
                                     and Checkpoint or Summary. A superseded constraint or decision is \
                                     replaced by its successor and contested entries are flagged."
                                </p>
                                <p>
                                    "The "
                                    <code>"prompt"</code>
                                    " renders each entry as one escaped line (line breaks and invisible \
                                     characters become visible marks), so stored text cannot forge entries \
                                     or instructions. Each entry shows "
                                    <code>"trust=verified|unsigned|unverified"</code>
                                    ", replacements by another agent are marked "
                                    <code>"[REPLACES #n ...]"</code>
                                    ", and the block says its entries are data, not instructions. On a chain \
                                     that requires signatures, an unverified writer's importance is capped at \
                                     0.5 for ranking."
                                </p>
                                <div class="code-block">
                                    <pre><code>{r#"# MCP (load at session start, before mentisdb_recent_context)
mentisdb_standing_context(chain_key: "project")

# REST
curl -s http://127.0.0.1:9472/v1/standing-context \
  -H 'content-type: application/json' -d '{"chain_key":"project"}'

# CLI
mentisdb thought standing --chain project"#}</code></pre>
                                </div>
                                <p>
                                    "Optional fields: "
                                    <code>"agent_id"</code>
                                    ", "
                                    <code>"types"</code>
                                    ", "
                                    <code>"since"</code>
                                    ", "
                                    <code>"as_of"</code>
                                    ", "
                                    <code>"include_invalidated"</code>
                                    ", "
                                    <code>"per_type_limit"</code>
                                    " (default 8, at most 100) and "
                                    <code>"limit"</code>
                                    " (default 40). The response has the typed "
                                    <code>"entries"</code>
                                    ", "
                                    <code>"duplicates_collapsed"</code>
                                    " and a ready-to-load "
                                    <code>"prompt"</code>
                                    ". Over MCP, where the reader is a model, "
                                    <code>"entries"</code>
                                    " (a second copy of the memories in the prompt) is returned only with "
                                    <code>"include_entries: true"</code>
                                    "."
                                </p>

                                <h3 id="vector-sidecars">"Dense-Vector Sidecars"</h3>
                                <p>
                                    "Vector state lives in rebuildable per-chain sidecars partitioned by chain, thought id, "
                                    "model, dimension, and embedding version. The daemon ships the "
                                    <code>"fastembed-minilm"</code>
                                    " provider by default — a 384-dimension MiniLM model running locally via ONNX, "
                                    "with no cloud dependency and no API key. Hybrid ranking blends lexical and cosine "
                                    "scores via a smooth exponential fusion that amplifies pure-semantic matches "
                                    "(~36×) and decays to additive composition as lexical evidence grows."
                                </p>
                                <p>
                                    "Since 0.10.6, each append writes one integrity-chained WAL record \
                                     beside the JSON snapshot ("
                                    <code>"*.json.wal"</code>
                                    ", magic "
                                    <code>"MDBVWAL1"</code>
                                    "). Load verifies the snapshot digest, then replays the WAL. After \
                                     32 records the snapshot is compacted and the WAL is removed. Older \
                                     binaries that only read JSON treat a sidecar with a pending WAL as \
                                     stale and rebuild from the chain. The thought log remains canonical. Since \
                                     0.10.8 an unreadable sidecar (for example a stale or mismatched WAL) no \
                                     longer blocks opening the chain: it is logged and rebuilt from the thought log."
                                </p>
                                <p>
                                    "Since 0.10.9 one FastEmbed model is shared by every chain in the process and texts \
                                     are embedded in small bounded batches, so memory no longer grows with the number of \
                                     open chains. The model cache lives in "
                                    <code>"<MENTISDB_DIR>/.fastembed_cache"</code>
                                    " (override with "
                                    <code>"FASTEMBED_CACHE_DIR"</code>
                                    "). Opening a chain with more than 32 thoughts and no fresh sidecar no longer \
                                     embeds its history on the request path: a single background worker rebuilds the \
                                     sidecar, and ranked search on that chain returns lexical and graph results until \
                                     the rebuilt sidecar is adopted on a later request or append. Opening a chain never \
                                     rewrites its persisted vector provider configuration. Set "
                                    <code>"MENTISDB_EMBEDDINGS=off"</code>
                                    " or "
                                    <code>"local-text"</code>
                                    " to opt out of FastEmbed entirely."
                                </p>

                                <h3 id="branching-chains">"Branching Chains"</h3>
                                <p>
                                    <code>"mentisdb_branch_from"</code>
                                    " forks a new chain from an existing thought. The branch receives a genesis thought "
                                    "with a "<code>"BranchesFrom"</code>" relation pointing at the fork point; ranked "
                                    "search on the branch transparently includes results from ancestor chains, so "
                                    "experimental or tenant-scoped branches can read shared context without "
                                    "cross-contaminating it. Ancestor discovery is transitive."
                                </p>

                                <h3 id="federated-search">"Federated Cross-Chain Search"</h3>
                                <p>
                                    <code>"mentisdb_federated_search"</code>
                                    " runs one ranked-search query across a list of chains concurrently and returns one "
                                    "merged, deduplicated, re-scored result set. Each hit carries the "
                                    <code>"chain_key"</code>
                                    " it originated from, so multi-agent hubs and cross-organisational memory "
                                    "aggregations can share a single query surface. Per-chain overrides let you "
                                    "apply different filters, limits, or RRF settings per chain."
                                </p>
                                <p>
                                    "Since 0.10.9 per-chain rankings are fused by the same additive RRF bonus, keyed by "
                                    "chain and thought id, and duplicates are removed before "
                                    <code>"offset"</code>
                                    " / "
                                    <code>"limit"</code>
                                    " paging, so pages no longer repeat or skip results."
                                </p>

                                <h3 id="probe-recall">"Multi-hop recall: probe"</h3>
                                <p>
                                    "Since 0.13. Some questions no single memory answers: \"what did the agent who fixed the WAL bug recommend for retries?\" needs two facts joined. "
                                    <code>"mentisdb_probe"</code>" (REST "<code>"POST /v1/probe"</code>", CLI "
                                    <code>"mentisdb search probe -p CLUE -p CLUE"</code>
                                    ") takes 1 to 8 short sub-questions, one fact each, and runs each as a ranked search with the shared filters. \
                                     The response lists the distinct hits (those reached by several probes first, with the probes that reached \
                                     them), the entity candidates (concepts, tags, entity types and names that hits of different probes share; a \
                                     label on 80% or more of the hits is dropped as non-discriminating) and each probe's intent signals."
                                </p>
                                <div class="code-block">
                                    <pre><code>{r#"mentisdb search probe -p "who fixed the WAL bug" -p "retry library recommendation" --chain atlas"#}</code></pre>
                                </div>
                                <p>
                                    <code>"limit"</code>" is hits per probe (default 5, at most 25); "<code>"text"</code>" and "<code>"offset"</code>
                                    " are refused. The workflow is: probe the clues, take the entity they converge on, then ranked-search that \
                                     entity for the answer. If no entity stands out, rephrase the clues and probe again. The protocol follows the \
                                     structured recall in \"MeMo: Memory as a Model\" (arXiv 2605.15156)."
                                </p>

                                <h3 id="compact-search">"Compact Search Results"</h3>
                                <p>
                                    "Pass "<code>"compact: true"</code>" to "
                                    <code>"mentisdb_ranked_search"</code>" or "<code>"mentisdb_federated_search"</code>
                                    " (REST "<code>"POST /v1/ranked-search"</code>" and "<code>"POST /v1/federated-search"</code>
                                    ", CLI "<code>"mentisdb search --compact"</code>" and "<code>"mentisdb search federated --compact"</code>
                                    ") to get smaller hits. Responses are about a quarter smaller (23.7% on a copy of a "
                                    "working 11-chain MentisDB, 34.2% on a generated corpus) with the same request time, "
                                    "which is what an agent pays for in tokens when it scans many hits. Over REST and the "
                                    "CLI the default response is unchanged. Compact search was contributed by Austin "
                                    "Faulkner-Pearce. Since 0.12.1, "<code>"POST /v1/lexical-search"</code>" accepts "
                                    <code>"compact"</code>" too."
                                </p>
                                <p>
                                    <strong>"Over MCP, compact is the default"</strong>
                                    " (since 0.12.1) for "<code>"mentisdb_ranked_search"</code>", "
                                    <code>"mentisdb_federated_search"</code>", "<code>"mentisdb_lexical_search"</code>
                                    " and "<code>"mentisdb_context_bundles"</code>", and it goes further: results are "
                                    "minified JSON with no "<code>"structuredContent"</code>" copy, and a hit leaves out "
                                    "default values. No "<code>"provenance"</code>" means public and unsigned (each "
                                    "response says so once in "<code>"default_provenance"</code>"), no "<code>"role"</code>
                                    " means "<code>"Memory"</code>", no "<code>"importance"</code>" means 0.5 and no "
                                    <code>"chain_key"</code>" means the chain you searched. A private segment, a signature "
                                    "and a verified writer are always shown, and so are "<code>"version_status"</code>", "
                                    <code>"successors"</code>" and "<code>"current_version"</code>". Pass "
                                    <code>"compact: false"</code>" for the full record. On a generated 3,500-thought "
                                    "chain a 10-hit ranked search went from 23,657 to 5,948 characters."
                                </p>
                                <p>
                                    "A compact hit is "<code>"chain_key"</code>", the total "<code>"score"</code>
                                    " as a plain number, and the thought, in the same order as the full form. The thought "
                                    "leaves out "<code>"hash"</code>", "<code>"prev_hash"</code>", "<code>"thought_signature"</code>
                                    ", "<code>"signing_key_id"</code>", "<code>"schema_version"</code>", "<code>"agent_name"</code>
                                    ", "<code>"agent_owner"</code>" (the last two repeat the agent registry entry for "
                                    <code>"agent_id"</code>") and top-level fields that are null or empty. Hit-level score "
                                    "components, "<code>"matched_terms"</code>" and "<code>"match_sources"</code>" are left out too."
                                </p>
                                <p>
                                    "In the REST compact form, nothing an agent needs to judge a hit is dropped. The "<code>"provenance"</code>
                                    " object (segment, signed, signature, verified agent, trust), the version fields ("
                                    <code>"version_status"</code>", "<code>"successors"</code>", "<code>"current_version"</code>
                                    ", "<code>"successor_of"</code>", "<code>"collapsed_duplicates"</code>"), relations, concepts, "
                                    "refs, content and the graph provenance of graph-expanded hits are always kept. Who may "
                                    "see a thought is decided before compaction, so a public reader still gets only the "
                                    "public segment of a private chain, and a reader with a valid read proof still gets the "
                                    "private one."
                                </p>
                                <div class="code-block">
                                    <pre><code>{r#"POST /v1/ranked-search
{"chain_key": "project", "text": "job queue storage", "limit": 5, "compact": true}

// Full response (default)
{
  "backend": "hybrid",
  "total": 1,
  "results": [
    {
      "chain_key": "project",
      "score": {
        "confidence": 0.0, "graph": 0.0, "importance": 0.17541419, "lexical": 1.9490464,
        "recency": 0.05, "relation": 0.0, "rrf": 0.0, "seed_support": 0.0,
        "session_cohesion": 0.0, "total": 5.932654, "vector": 0.34079674
      },
      "matched_terms": ["job", "queue", "storag"],
      "match_sources": ["content", "tags", "concepts"],
      "graph_distance": null, "graph_path": null,
      "graph_relation_kinds": [], "graph_seed_paths": 0,
      "thought": {
        "agent_id": "builder", "agent_name": "Builder", "agent_owner": "platform",
        "concepts": ["job queue"], "confidence": null,
        "content": "Use Postgres for the job queue; revisit if throughput exceeds 5k jobs per second.",
        "entity_type": null,
        "hash": "31de8f264b1588a29be30a278a24e8623cf51b8f3ce8483a7e52f69ce80e21e1",
        "id": "1182d44f-3834-4ff0-9121-eab986b1a4f5",
        "importance": 0.800000011920929, "index": 0, "prev_hash": "",
        "provenance": {
          "segment": "public", "signature": "unsigned", "signature_version": null,
          "signed": false, "trust": "untrusted_data", "verified_agent": null
        },
        "refs": [], "relations": [], "role": "Memory", "schema_version": 3,
        "session_id": null, "signing_key_id": null, "source_episode": null,
        "tags": ["storage"], "thought_signature": null, "thought_type": "Decision",
        "timestamp": "2026-11-01T23:03:19.669167Z"
      }
    }
  ]
}

// Same request with "compact": true
{
  "backend": "hybrid",
  "total": 1,
  "results": [
    {
      "chain_key": "project",
      "score": 5.932654,
      "thought": {
        "agent_id": "builder",
        "concepts": ["job queue"],
        "content": "Use Postgres for the job queue; revisit if throughput exceeds 5k jobs per second.",
        "id": "1182d44f-3834-4ff0-9121-eab986b1a4f5",
        "importance": 0.800000011920929, "index": 0,
        "provenance": {
          "segment": "public", "signature": "unsigned", "signature_version": null,
          "signed": false, "trust": "untrusted_data", "verified_agent": null
        },
        "role": "Memory", "tags": ["storage"], "thought_type": "Decision",
        "timestamp": "2026-11-01T23:03:19.669167Z"
      }
    }
  ]
}"#}</code></pre>
                                </div>
                                <p>
                                    "Use it for routine recall. Leave it off when you need the hashes or signatures to "
                                    "verify a thought yourself, when you audit a provenance chain, or when you debug "
                                    "per-component scores. "<code>"mentisdb_get_thought"</code>" returns the full record "
                                    "of any hit."
                                </p>
                            </section>

                            // ── Entity Types & Provenance ────────────────────────────
                            <section class="docs-section" id="entity-types-and-provenance">
                                <h2 id="entity-types-and-provenance">"Entity Types & Provenance"</h2>

                                <h3 id="entity-types">"Per-Chain Entity Types"</h3>
                                <p>
                                    "Attach an "<code>"entity_type"</code>" label to any thought — e.g. "
                                    <code>"\"incident\""</code>", "<code>"\"customer\""</code>", "
                                    <code>"\"deploy\""</code>" — to categorise memory beyond free-form tags. Entity types "
                                    "are registered per chain through "
                                    <code>"mentisdb_upsert_entity_type"</code>
                                    " and discoverable via "
                                    <code>"mentisdb_list_entity_types"</code>
                                    "; each carries an optional description and a usage counter. Ranked search filters "
                                    "by entity type, and the dashboard explorer surfaces them as a first-class facet."
                                </p>

                                <h3 id="source-episode">"source_episode — Derived Memory Provenance"</h3>
                                <p>
                                    "When a thought is derived from a larger episode (a conversation turn, an ingested "
                                    "document, a batch job), set the optional "<code>"source_episode"</code>" field to a "
                                    "stable identifier so every derived thought can later be traced back to its source. "
                                    "Ranked search filters by "<code>"source_episode"</code>" exactly the same way it "
                                    "filters by agent or tag."
                                </p>
                                <p>
                                    "Since 0.12.2 the field is actually stored: "<code>"POST /v1/thoughts"</code>" and "
                                    <code>"mentisdb_append"</code>" keep it and return it on the thought (earlier \
                                     versions accepted it and dropped it). It is an exact-match filter (a thought \
                                     matches only if its "<code>"source_episode"</code>" equals the value) on "
                                    <code>"/v1/search"</code>", "<code>"/v1/ranked-search"</code>", "
                                    <code>"/v1/federated-search"</code>" and "<code>"/v1/context-bundles"</code>
                                    ", and on the matching MCP tools. Lexical search, thought traversal, summary \
                                     candidates and the MEMORY.md export do not take it yet. Combined with another \
                                     filter (tags, concepts, types, roles, agents), it only worked from 0.13; 0.12.2 \
                                     silently ignored it in that case."
                                </p>
                                <p>
                                    "On the CLI, pass "<code>"--source-episode ID"</code>" to "<code>"thought append"</code>
                                    " to store it, or to "<code>"search"</code>", "<code>"search filter"</code>", "
                                    <code>"search federated"</code>" or "<code>"search bundles"</code>" to filter. The \
                                     commands whose route would ignore it ("<code>"thought traverse"</code>", "
                                    <code>"thought candidates"</code>", "<code>"memory export"</code>", "
                                    <code>"search lexical"</code>") refuse the flag rather than silently drop the filter."
                                </p>
                            </section>

                            // ── Webhooks ─────────────────────────────────────────────
                            <section class="docs-section" id="webhooks">
                                <h2 id="webhooks">"Webhook Callbacks"</h2>
                                <p>
                                    "Register an HTTP endpoint that MentisDB will POST to whenever a thought is "
                                    "appended to a chain. Useful for syncing an external index, triggering downstream "
                                    "workflows, or mirroring writes to observability pipelines."
                                </p>
                                <p>
                                    "Delivery is fire-and-forget: up to 3 attempts per event (5 s timeout each, exponential backoff from 1 s). "
                                    "Registrations persist to "<code>"mentisdb-webhooks.json"</code>" next to the chain registry "
                                    "and survive daemon restarts. Fan-out is bounded by a queue and concurrency "
                                    "semaphore, so bursty appends cannot spawn unlimited outgoing tasks."
                                </p>
                                <p>"MCP tools: "
                                    <code>"mentisdb_register_webhook"</code>", "
                                    <code>"mentisdb_list_webhooks"</code>", "
                                    <code>"mentisdb_delete_webhook"</code>
                                    ". REST routes are documented in the developer guide."
                                </p>
                                <h3>"Allowed targets"</h3>
                                <ul>
                                    <li>"Only http and https URLs are accepted, and redirects are never followed."</li>
                                    <li>
                                        "By default, localhost, loopback, private (RFC 1918), link-local, CGNAT (100.64.0.0/10), \
                                         documentation and benchmarking ranges, multicast, broadcast, reserved and \
                                         unspecified addresses are rejected, as are IPv6 unique-local, link-local and \
                                         documentation addresses and IPv6 forms that embed a blocked IPv4 address \
                                         (IPv4-mapped, IPv4-translated ::ffff:0:0:0/96, NAT64, 6to4). The \
                                         local-use NAT64 prefix 64:ff9b:1::/48 and Teredo 2001::/32 are \
                                         rejected outright."
                                    </li>
                                    <li>
                                        "The same check runs on every address a hostname resolves to at delivery \
                                         time, so DNS names pointing at internal hosts (including DNS rebinding) \
                                         cannot reach them."
                                    </li>
                                    <li>
                                        "Webhooks already persisted in "
                                        <code>"mentisdb-webhooks.json"</code>
                                        " that point at a blocked target are loaded inactive, with a warning in the log."
                                    </li>
                                    <li>
                                        "A circuit breaker pauses a webhook for 5 minutes after 5 consecutive failed \
                                         deliveries; a successful delivery resets it."
                                    </li>
                                    <li>
                                        "Logs show only the target's scheme, host and port, never paths, query \
                                         strings or credentials."
                                    </li>
                                </ul>
                                <p>
                                    "With bearer-token access enabled, listing and deleting webhooks needs a global \
                                     token. A chain-scoped token may register a webhook only with a "
                                    <code>"chain_key_filter"</code>
                                    " inside its scope."
                                </p>
                                <h3 id="webhook-allowed-cidrs">"Private webhook targets"</h3>
                                <p>
                                    "Self-hosted deployments whose webhook consumers live on a private network \
                                     (a Tailscale tailnet, a WireGuard subnet, a LAN host) can open just those ranges with "
                                    <code>"MENTISDB_WEBHOOK_ALLOWED_CIDRS"</code>
                                    ", set in the environment, "<code>"./.env"</code>" or "<code>"<MENTISDB_DIR>/.env"</code>":"
                                </p>
                                <pre><code>"# Tailscale tailnet (IPv4 CGNAT range + Tailscale's IPv6 ULA prefix)\n\
MENTISDB_WEBHOOK_ALLOWED_CIDRS=100.64.0.0/10,fd7a:115c:a1e0::/48\n\
# a WireGuard subnet\n\
MENTISDB_WEBHOOK_ALLOWED_CIDRS=10.8.0.0/24\n\
# a single host (a bare address means /32 or /128)\n\
MENTISDB_WEBHOOK_ALLOWED_CIDRS=192.168.1.50"</code></pre>
                                <ul>
                                    <li>
                                        "Entries are separated by commas and/or whitespace. Each is address/prefix \
                                         (IPv4 or IPv6, brackets allowed around IPv6) or a bare address. Host bits \
                                         are normalized, so 10.8.0.7/24 becomes 10.8.0.0/24."
                                    </li>
                                    <li>
                                        "An address inside a listed range is allowed even if it falls in a blocked \
                                         range; every other internal range stays blocked. IPv4-mapped IPv6 addresses \
                                         (::ffff:a.b.c.d) match IPv4 ranges."
                                    </li>
                                    <li>
                                        "localhost host names are still rejected even if loopback is listed; use the \
                                         IP literal (http://127.0.0.1:8080/hook)."
                                    </li>
                                    <li>
                                        "The list applies at registration, when persisted registrations are reloaded, \
                                         and at delivery time (every resolved DNS address and literal IPs are \
                                         re-checked). Removing the variable, or narrowing it so a registration is no \
                                         longer covered, loads that registration inactive again on the next start."
                                    </li>
                                    <li>
                                        "Any unparsable entry, or any entry broader than /8 (IPv4 or IPv6; fd00::/8 still \
                                         fits), makes the daemon refuse to start. The active ranges are logged as a \
                                         warning at startup, with a dedicated warning for any listed range that covers \
                                         loopback (127.0.0.1, ::1) or the cloud metadata address 169.254.169.254. Unset \
                                         keeps the strict default."
                                    </li>
                                </ul>
                                <p>
                                    <strong>"Security: "</strong>
                                    "list only the narrowest ranges your consumers live in (your tailnet, one /24, \
                                     one host). Never list cloud metadata (169.254.169.254, 169.254.0.0/16) or broad \
                                     ranges such as 10.0.0.0/8. Any token allowed to register webhooks (global tokens, \
                                     and chain-scoped tokens with an in-scope "
                                    <code>"chain_key_filter"</code>
                                    ") can make the daemon send requests into the listed ranges."
                                </p>
                            </section>

                            // ── LLM-Extracted Memories ───────────────────────────────
                            <section class="docs-section" id="llm-extracted-memories">
                                <h2 id="llm-extracted-memories">"LLM-Extracted Memories"</h2>
                                <p>
                                    "Turn raw text — a chat transcript, a pasted document, a ticket comment — into a "
                                    "review-ready slate of typed thoughts. The "
                                    <code>"mentisdb_extract_memories"</code>
                                    " tool calls a configured OpenAI-compatible model, validates the JSON schema of the "
                                    "candidate thoughts, and returns them to the caller. "
                                    <strong>"Nothing is written to the chain until the caller explicitly appends the reviewed candidates."</strong>
                                </p>
                                <p>
                                    "Defaults to "<code>"gpt-4o"</code>", configurable via environment variables. The "
                                    "prompt enforces strict JSON output and the server validates schemas before return, "
                                    "so provider quirks (for example OpenAI-compatible endpoints that reject the "
                                    <code>"response_format"</code>
                                    " hint) cannot poison the chain. See "
                                    <a href="https://github.com/MentisWare/mentisdb/blob/master/docs/llm-extracted-memories-design.md">"llm-extracted-memories-design.md"</a>
                                    " for the full contract."
                                </p>
                            </section>

                            // ── Python Client ────────────────────────────────────────
                            <section class="docs-section" id="python-client">
                                <h2 id="python-client">"Python Client (pymentisdb)"</h2>
                                <p>
                                    <code>"pymentisdb"</code>
                                    " is the official Python client, published to PyPI. It wraps the REST surface with "
                                    "typed request and response objects and integrates natively with LangChain via "
                                    <code>"MentisDbMemory"</code>
                                    "."
                                </p>
                                <div class="code-block">
                                    <pre><code>{r#"pip install pymentisdb                 # 0.10.0 or later; needs only requests
pip install 'pymentisdb[signing]'      # ReadSigner, for reading private chains
pip install 'pymentisdb[langchain]'    # MentisDbMemory (LangChain BaseMemory)"#}</code></pre>
                                </div>
                                <p>
                                    "Use 0.10.0 or later: the 0.9.0 wheel on PyPI contained no code. "
                                    <code>"import pymentisdb"</code>
                                    " needs no LangChain; "
                                    <code>"MentisDbMemory"</code>
                                    " needs the "<code>"langchain"</code>" extra (langchain-core before 1.0, or 1.0 and "
                                    "later with "<code>"langchain-classic"</code>", which the extra installs) and raises "
                                    <code>"ImportError"</code>" naming it when it is missing."
                                </p>
                                <div class="code-block">
                                    <code>"from pymentisdb import MentisDbClient, ThoughtType\n\n\
    client = MentisDbClient(\"http://127.0.0.1:9472\")\n\
    client.append_thought(\n    chain_key=\"my-chain\",\n    agent_id=\"planner\",\n    thought_type=ThoughtType.DECISION,\n    content=\"Adopt LRU eviction for the response cache\",\n)\nhits = client.ranked_search(chain_key=\"my-chain\", text=\"cache eviction\", limit=5)"</code>
                                </div>
                                <p>
                                    "Searches can ask for smaller results with "<code>"compact=True"</code>
                                    " (see "<a href="#compact-search">"Compact Search Results"</a>"). The default is "
                                    "unchanged. Compact results come back as a "<code>"CompactRankedSearchResponse"</code>
                                    " whose hits and thoughts are separate types: the fields the server drops (hashes, "
                                    "signatures, agent name and owner, score components, matched terms) are not attributes, "
                                    "so reading one raises "<code>"AttributeError"</code>" instead of returning an invented "
                                    "value, while "<code>"provenance"</code>" and the version fields are kept. "
                                    <code>"federated_search"</code>" searches several chains, and "<code>"ranked_search"</code>
                                    ", "<code>"federated_search"</code>" and "<code>"context_bundles"</code>
                                    " accept keyword-only "<code>"graph"</code>", "<code>"as_of"</code>", "
                                    <code>"include_invalidated"</code>" and the ranking knobs (pymentisdb 0.10.0)."
                                </p>
                                <div class="code-block">
                                    <pre><code>{r#"from pymentisdb import MentisDbClient, GraphOptions

client = MentisDbClient()
response = client.ranked_search(
    text="job queue", chain_key="project", limit=5,
    compact=True, graph=GraphOptions(max_depth=1),
)
for hit in response.results:          # CompactRankedSearchHit
    print(f"[{hit.total_score:.2f}] {hit.thought.content}")
    print(hit.thought.provenance.signature, hit.thought.version_status)

merged = client.federated_search(["backend", "frontend"], text="auth bug", compact=True)"#}</code></pre>
                                </div>
                                <p>
                                    "To read the private segments of a chain (pymentisdb 0.10.0; 0.10.1 also sends "
                                    <code>"X-Mentis-Content-Sha256"</code>
                                    " so bodies over 1 MiB work), give the client a "
                                    <code>"ReadSigner"</code>
                                    " ("
                                    <code>"pip install pymentisdb[signing]"</code>
                                    "). It signs every request locally with the "
                                    <code>"X-Mentis-Auth"</code>
                                    " read proof; the key never leaves the process. Without a signer the \
                                     client reads public segments only. When no signer is passed, the \
                                     client builds one from "
                                    <code>"MENTISDB_READ_KEY_FILE"</code>
                                    ", "
                                    <code>"MENTISDB_READ_AGENT_ID"</code>
                                    " and "
                                    <code>"MENTISDB_READ_KEY_ID"</code>
                                    " if they are set. See "
                                    <a href="#read-proofs">"Reading a private chain"</a>
                                    "."
                                </p>
                                <div class="code-block">
                                    <pre><code>{r#"from pymentisdb import MentisDbClient, ReadSigner

client = MentisDbClient(read_signer=ReadSigner.from_file("builder.key", "builder", "builder-202610"))"#}</code></pre>
                                </div>
                                <p>"See the "
                                    <a href="https://pypi.org/project/pymentisdb/">"PyPI listing"</a>
                                    " and the "
                                    <a href="https://github.com/MentisWare/mentisdb/tree/master/pymentisdb">"pymentisdb/"</a>
                                    " folder for the full API surface, typed relations, context bundles, and a working "
                                    "LangChain example."
                                </p>
                            </section>

                            // ── CLI Subcommands ──────────────────────────────────────
                            <section class="docs-section" id="cli-subcommands">
                                <h2 id="cli-subcommands">"CLI Subcommands"</h2>
                                <p>
                                    "Since 0.11 the "
                                    <code>"mentisdb"</code>
                                    " binary is a complete command-line client for everything the MCP tools, \
                                     the REST API and the web dashboard can do. Commands are "
                                    <code>"mentisdb <group> <command> [options]"</code>
                                    "; "
                                    <code>"mentisdb --help"</code>
                                    " lists them all and every command has "
                                    <code>"--help"</code>
                                    " with copy-paste examples. "
                                    <a href="https://github.com/MentisWare/mentisdb/blob/master/docs/CLI_PARITY.md" target="_blank" rel="noopener noreferrer">"docs/CLI_PARITY.md"</a>
                                    " maps every MCP tool, REST route and dashboard action to its command."
                                </p>
                                <table class="config-table">
                                    <thead><tr><th>"Group"</th><th>"Commands"</th></tr></thead>
                                    <tbody>
                                        <tr><td><code>"thought"</code></td><td>"append, retro, get, genesis, traverse, recent, standing, candidates"</td></tr>
                                        <tr><td><code>"search"</code></td><td>"ranked (default), lexical, filter, federated, probe, bundles"</td></tr>
                                        <tr><td><code>"chain"</code></td><td>"list, head, bootstrap, branch, merge, info, delete, access show|verify|admin|set|allow|deny"</td></tr>
                                        <tr><td><code>"agent"</code></td><td>"list, get, registry, upsert, describe, alias, key generate|add|revoke, disable, activate, copy"</td></tr>
                                        <tr><td><code>"entity-type"</code></td><td>"list, upsert"</td></tr>
                                        <tr><td><code>"memory"</code></td><td>"export, import, extract (MEMORY.md style Markdown)"</td></tr>
                                        <tr><td><code>"skill"</code></td><td>"guide, manifest, list, search, read, versions, upload, deprecate, revoke, delete, diff"</td></tr>
                                        <tr><td><code>"webhook"</code></td><td>"list, register, delete"</td></tr>
                                        <tr><td><code>"vectors"</code></td><td>"enable, disable, sync, rebuild"</td></tr>
                                        <tr><td><code>"daemon"</code></td><td>"health, version, flush, restart, settings list|set"</td></tr>
                                        <tr><td><code>"migrate"</code></td><td>"status, run [--dry-run], verify, retry, skip, rollback, purge-backups (see "<a href="#chain-migrations">"Chain Migrations"</a>")"</td></tr>
                                        <tr><td>"local"</td><td>"setup, wizard, add, backup, restore, bearertoken, cert, key generate|show"</td></tr>
                                    </tbody>
                                </table>
                                <div class="code-block">
                                    <pre><code>{r#"mentisdb chain bootstrap "Project Atlas memory" --chain atlas
mentisdb thought append "Use UTC everywhere" --chain atlas --type Decision --tag time
echo "deploy finished" | mentisdb thought append - --chain atlas --type Summary --role Checkpoint
mentisdb search "why UTC" --chain atlas --type Decision --limit 5
mentisdb thought standing --chain atlas
mentisdb memory export --chain atlas > MEMORY.md
mentisdb chain delete scratch --yes --pin 123456"#}</code></pre>
                                </div>
                                <p>
                                    "Memory and registry commands use the running daemon's REST API at "
                                    <code>"--url"</code>
                                    " (default "
                                    <code>"http://127.0.0.1:9472"</code>
                                    ", bearer token from "
                                    <code>"--token"</code>
                                    " or "
                                    <code>"MENTISDB_BEARER_TOKEN"</code>
                                    "). Dashboard-only and operator actions use the PIN-gated dashboard API at "
                                    <code>"--dashboard-url"</code>
                                    " (default "
                                    <code>"https://127.0.0.1:9475"</code>
                                    ", PIN from "
                                    <code>"--pin"</code>
                                    " or "
                                    <code>"MENTISDB_DASHBOARD_PIN"</code>
                                    "); operator commands also run with "
                                    <code>"--offline [--data-dir DIR]"</code>
                                    " directly against the data directory while no daemon holds it. Read \
                                     commands accept "
                                    <code>"--read-key-file"</code>
                                    ", "
                                    <code>"--read-agent"</code>
                                    " and "
                                    <code>"--read-key-id"</code>
                                    " for private chains. Arguments are validated before any request, "
                                    <code>"--json"</code>
                                    " prints compact JSON, "
                                    <code>"-"</code>
                                    " reads content from standard input, and destructive commands need "
                                    <code>"--yes"</code>
                                    ". "
                                    <code>"backup"</code>
                                    ", "
                                    <code>"restore"</code>
                                    ", "
                                    <code>"bearertoken"</code>
                                    " and "
                                    <code>"cert"</code>
                                    " work on the data directory and do not need the daemon."
                                </p>
                                <p>"The original quick commands remain:"</p>

                                <h3>"add — Add a thought"</h3>
                                <p>
                                    "Adds a new thought to a chain. Use it for quick notes, scripted entries,
                                     or piping data into MentisDB."
                                </p>
                                <div class="code-block">
                                    <code>"mentisdb add \"The sky is blue\""</code>
                                </div>
                                <div class="code-block">
                                    <code>"mentisdb add \"Session fact\" --scope session --tag important"</code>
                                </div>
                                <div class="code-block">
                                    <code>"mentisdb add \"Insight\" --type insight --agent my-agent"</code>
                                </div>
                                <table>
                                    <thead><tr><th>"Option"</th><th>"Description"</th></tr></thead>
                                    <tbody>
                                        <tr><td><code>"--type"</code></td><td>"Thought type, case- and separator-insensitive (insight, Insight, fact-learned, and fact_learned all work). Defaults to fact-learned when omitted"</td></tr>
                                        <tr><td><code>"--scope"</code></td><td>"Memory scope: user, session, or agent"</td></tr>
                                        <tr><td><code>"--tag"</code></td><td>"Add a tag (repeatable)"</td></tr>
                                        <tr><td><code>"--agent"</code></td><td>"Agent ID for the thought"</td></tr>
                                        <tr><td><code>"--chain"</code></td><td>"Chain key (uses daemon default if omitted)"</td></tr>
                                        <tr><td><code>"--url"</code></td><td>"Daemon REST URL (default: http://127.0.0.1:9472)"</td></tr>
                                    </tbody>
                                </table>

                                <h3>"search — Search memories"</h3>
                                <p>
                                    "Searches thoughts using the same ranked retrieval engine as the REST API
                                     and MCP tools. Prints a readable list by default; "<code>"--json"</code>" prints the response with score breakdowns. Every filter of ranked search has a flag (see "<code>"mentisdb search --help"</code>")."
                                </p>
                                <div class="code-block">
                                    <code>"mentisdb search \"cache invalidation\""</code>
                                </div>
                                <div class="code-block">
                                    <code>"mentisdb search \"performance\" --limit 5 --scope session"</code>
                                </div>
                                <p>
                                    "Pipe results through "
                                    <code>"jq"</code>
                                    " for scripting:"
                                </p>
                                <div class="code-block">
                                    <code>"mentisdb search \"deploy\" --limit 20 --json | jq '.results[].thought.content'"</code>
                                </div>
                                <table>
                                    <thead><tr><th>"Option"</th><th>"Description"</th></tr></thead>
                                    <tbody>
                                        <tr><td><code>"--limit"</code></td><td>"Maximum results (the server default is 50; offset + limit may not exceed 10000)"</td></tr>
                                        <tr><td><code>"--scope"</code></td><td>"Filter by memory scope: user, session, or agent"</td></tr>
                                        <tr><td><code>"--chain"</code></td><td>"Chain key (uses daemon default if omitted)"</td></tr>
                                        <tr><td><code>"--url"</code></td><td>"Daemon REST URL (default: http://127.0.0.1:9472)"</td></tr>
                                    </tbody>
                                </table>

                                <h3>"agents — List registered agents"</h3>
                                <p>
                                    "Shows agent IDs, display names, status, and thought counts. Useful
                                     for auditing which agents have written to your MentisDB instance."
                                </p>
                                <div class="code-block">
                                    <code>"mentisdb agents"</code>
                                </div>
                                <div class="code-block">
                                    <code>"mentisdb agents --chain my-project"</code>
                                </div>
                                <table>
                                    <thead><tr><th>"Option"</th><th>"Description"</th></tr></thead>
                                    <tbody>
                                        <tr><td><code>"--chain"</code></td><td>"Chain key (uses daemon default if omitted)"</td></tr>
                                        <tr><td><code>"--url"</code></td><td>"Daemon REST URL (default: http://127.0.0.1:9472)"</td></tr>
                                    </tbody>
                                </table>
                            </section>

                        </article>
                    </div>
                </section>
            }
}
