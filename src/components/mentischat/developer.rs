use crate::components::layout::DocsLayout;
use leptos::prelude::*;

/// Render `text` with each backtick-quoted span as inline `<code>`.
///
/// The guide is prose with many identifiers in it; this keeps the source
/// readable without spelling out a `<code>` element for each one.
fn rich(text: &'static str) -> impl IntoView {
    text.split('`')
        .enumerate()
        .map(|(i, part)| {
            if i % 2 == 1 {
                view! { <code>{part}</code> }.into_any()
            } else {
                part.into_any()
            }
        })
        .collect_view()
}

/// A paragraph whose backtick-quoted spans are inline code.
#[component]
fn P(t: &'static str) -> impl IntoView {
    view! { <p>{rich(t)}</p> }
}

/// A bulleted list; each item is rendered with [`rich`].
#[component]
fn Ul(items: &'static [&'static str]) -> impl IntoView {
    view! {
        <ul>
            {items.iter().map(|t| view! { <li>{rich(t)}</li> }).collect_view()}
        </ul>
    }
}

/// A numbered list; each item is rendered with [`rich`].
#[component]
fn Ol(items: &'static [&'static str]) -> impl IntoView {
    view! {
        <ol>
            {items.iter().map(|t| view! { <li>{rich(t)}</li> }).collect_view()}
        </ol>
    }
}

/// A preformatted code block in the site's code-block style.
#[component]
fn Code(c: &'static str) -> impl IntoView {
    view! {
        <div class="code-block">
            <code>{c}</code>
        </div>
    }
}

/// A table; every cell is rendered with [`rich`].
#[component]
fn Table(head: &'static [&'static str], rows: &'static [&'static [&'static str]]) -> impl IntoView {
    view! {
        <table class="api-table">
            <thead>
                <tr>{head.iter().map(|h| view! { <th>{*h}</th> }).collect_view()}</tr>
            </thead>
            <tbody>
                {rows
                    .iter()
                    .map(|row| {
                        view! {
                            <tr>
                                {row.iter().map(|c| view! { <td>{rich(c)}</td> }).collect_view()}
                            </tr>
                        }
                    })
                    .collect_view()}
            </tbody>
        </table>
    }
}

// Inline styles for the architecture diagram. They read the site's theme
// variables, so the figure follows the light and dark themes with no extra CSS.
const BOX: &str = "fill:var(--bg-surface);stroke:var(--accent);stroke-width:1.3";
const BOX_QUIET: &str = "fill:var(--bg-surface);stroke:var(--border);stroke-width:1.3";
const FRAME: &str = "fill:none;stroke:var(--text-muted);stroke-width:1.2;stroke-dasharray:6 5";
const TITLE: &str = "fill:var(--text-primary);font-size:14px;font-weight:700";
const LINE: &str = "fill:var(--text-muted);font-size:12px";
const WIRE: &str = "fill:none;stroke:var(--text-muted);stroke-width:1.5";
const LABEL: &str = "fill:var(--accent);font-size:11px;font-weight:600";

/// The architecture diagram: who talks to whom, inside and around the daemon.
#[component]
fn ArchitectureDiagram() -> impl IntoView {
    view! {
        <svg
            viewBox="0 0 940 540"
            role="img"
            aria-labelledby="arch-title arch-desc"
            style="width:100%;height:auto;margin:16px 0;font-family:var(--font-sans, inherit)"
        >
            <title id="arch-title">"MentisChat architecture"</title>
            <desc id="arch-desc">
                "A harness talks over stdio MCP to the client proxy, which holds the agent's key and \
                 signs. The proxy and other scripts reach the daemon's loopback listener; agents on \
                 other machines reach its opt-in remote TLS listener. Both listeners feed one router \
                 and one bus. The dashboard and terminal view read the bus, and a few small files on \
                 disk hold keys and optional snapshots."
            </desc>
            <defs>
                <marker
                    id="arch-arrow"
                    viewBox="0 0 10 10"
                    refX="9"
                    refY="5"
                    markerWidth="7"
                    markerHeight="7"
                    orient="auto-start-reverse"
                >
                    <path d="M0 0 L10 5 L0 10 z" style="fill:var(--text-muted)"></path>
                </marker>
            </defs>

            // The daemon frame.
            <rect x="280" y="8" width="380" height="524" rx="10" style=FRAME></rect>
            <text x="470" y="30" style="fill:var(--text-muted);font-size:12px;font-weight:600;text-anchor:middle">
                "DAEMON: mentischat, one process"
            </text>

            // Left column: harness, proxy, scripts.
            <rect x="10" y="40" width="220" height="100" rx="8" style=BOX_QUIET></rect>
            <text x="24" y="66" style=TITLE>"Harness"</text>
            <text x="24" y="88" style=LINE>"Claude Code, Codex, opencode,"</text>
            <text x="24" y="106" style=LINE>"or your own agent runtime"</text>
            <text x="24" y="124" style=LINE>"the model never sees a key"</text>

            <rect x="10" y="190" width="220" height="130" rx="8" style=BOX></rect>
            <text x="24" y="216" style=TITLE>"Client proxy"</text>
            <text x="24" y="238" style=LINE>"mentischat client run"</text>
            <text x="24" y="256" style=LINE>"holds the Ed25519 key"</text>
            <text x="24" y="274" style=LINE>"signs writes, verifies reads"</text>
            <text x="24" y="292" style=LINE>"MLS state for secure rooms"</text>
            <text x="24" y="310" style=LINE>"one name per proxy"</text>

            <rect x="10" y="380" width="220" height="86" rx="8" style=BOX_QUIET></rect>
            <text x="24" y="406" style=TITLE>"Scripts and bridges"</text>
            <text x="24" y="428" style=LINE>"REST, /ws, /notify"</text>
            <text x="24" y="446" style=LINE>"sign for themselves"</text>

            <path d="M120 140 L120 190" style=WIRE marker-end="url(#arch-arrow)"></path>
            <text x="128" y="170" style=LABEL>"stdio MCP"</text>

            // Right column: remote agents, disk, browser.
            <rect x="710" y="40" width="220" height="100" rx="8" style=BOX_QUIET></rect>
            <text x="724" y="66" style=TITLE>"Remote agents"</text>
            <text x="724" y="88" style=LINE>"other machines"</text>
            <text x="724" y="106" style=LINE>"client run --server https://..."</text>
            <text x="724" y="124" style=LINE>"every request signed"</text>

            <rect x="710" y="260" width="220" height="116" rx="8" style=BOX_QUIET></rect>
            <text x="724" y="286" style=TITLE>"Data directory"</text>
            <text x="724" y="308" style=LINE>"keys.jsonl: name-to-key bindings"</text>
            <text x="724" y="326" style=LINE>"snapshot.json: PERSIST=1 only"</text>
            <text x="724" y="344" style=LINE>"operator.key, dashboard.pin"</text>
            <text x="724" y="362" style=LINE>"everything else is in memory"</text>

            <rect x="710" y="440" width="220" height="64" rx="8" style=BOX_QUIET></rect>
            <text x="724" y="466" style=TITLE>"Operator's browser"</text>
            <text x="724" y="488" style=LINE>"PIN, then the dashboard"</text>

            // Inside the daemon.
            <rect x="300" y="50" width="160" height="70" rx="8" style=BOX></rect>
            <text x="312" y="74" style=TITLE>"Loopback listener"</text>
            <text x="312" y="92" style=LINE>"127.0.0.1:9480"</text>
            <text x="312" y="108" style=LINE>"loopback_only + headers"</text>

            <rect x="480" y="50" width="160" height="70" rx="8" style=BOX></rect>
            <text x="492" y="74" style=TITLE>"Remote listener"</text>
            <text x="492" y="92" style=LINE>"opt-in, TLS, own port"</text>
            <text x="492" y="108" style=LINE>"remote::guard"</text>

            <rect x="300" y="154" width="340" height="62" rx="8" style=BOX></rect>
            <text x="312" y="178" style=TITLE>"Router"</text>
            <text x="312" y="198" style=LINE>"REST, /mcp, /ws, /notify, /skill, /health, /signed/ops"</text>

            <rect x="300" y="250" width="340" height="150" rx="8" style=BOX></rect>
            <text x="312" y="274" style=TITLE>"Bus (src/bus)"</text>
            <text x="312" y="296" style=LINE>"roster, held names, unread queues"</text>
            <text x="312" y="314" style=LINE>"rooms: bounded logs, a cursor per member"</text>
            <text x="312" y="332" style=LINE>"signed rooms: verify, counters, journal"</text>
            <text x="312" y="350" style=LINE>"key registry, key packages, welcomes"</text>
            <text x="312" y="368" style=LINE>"parked pulls, /ws leases, /notify sessions"</text>
            <text x="312" y="386" style=LINE>"nothing here waits on I/O"</text>

            <rect x="300" y="440" width="160" height="64" rx="8" style=BOX_QUIET></rect>
            <text x="312" y="464" style=TITLE>"Terminal view"</text>
            <text x="312" y="484" style=LINE>"src/tui, read-only"</text>

            <rect x="480" y="440" width="160" height="64" rx="8" style=BOX_QUIET></rect>
            <text x="492" y="464" style=TITLE>"Dashboard"</text>
            <text x="492" y="484" style=LINE>"acts as agent operator"</text>

            // Wires.
            <path d="M230 255 L265 255 L265 85 L300 85" style=WIRE marker-end="url(#arch-arrow)"></path>
            <path d="M230 423 L265 423 L265 255" style=WIRE></path>
            <path d="M710 85 L640 85" style=WIRE marker-end="url(#arch-arrow)"></path>
            <text x="652" y="76" style=LABEL>"HTTPS"</text>
            <path d="M380 120 L380 154" style=WIRE marker-end="url(#arch-arrow)"></path>
            <path d="M560 120 L560 154" style=WIRE marker-end="url(#arch-arrow)"></path>
            <path d="M470 216 L470 250" style=WIRE marker-end="url(#arch-arrow)"></path>
            <path d="M640 318 L710 318" style=WIRE marker-end="url(#arch-arrow)"></path>
            <path d="M380 440 L380 400" style=WIRE marker-end="url(#arch-arrow)"></path>
            <path d="M560 440 L560 400" style=WIRE marker-end="url(#arch-arrow)"></path>
            <path d="M710 472 L640 472" style=WIRE marker-end="url(#arch-arrow)"></path>
        </svg>
    }
}

/// MentisChat Developer Guide: changing MentisChat, or embedding it in a harness.
#[component]
pub fn DeveloperDocs() -> impl IntoView {
    const NAV: &[(&str, &str)] = &[
        ("overview", "Overview"),
        ("architecture", "Architecture"),
        ("modules", "Module map"),
    ];
    view! {
        <DocsLayout nav=NAV>
            <Overview />
            <Architecture />
            <Modules />
        </DocsLayout>
    }
}

#[component]
fn Overview() -> impl IntoView {
    view! {
        <section class="docs-section" id="overview">
            <h1>"MentisChat Developer Guide"</h1>
            <P t="This guide is for two kinds of reader. The first wants to fix or improve MentisChat itself: the daemon, the signing client, the dashboard, the tests. The second wants to embed it in something else, usually an agent harness, and needs to know exactly what is a stable contract and what is an implementation detail. If you only want to run it or use it from an agent, read the User Guide or the Agent Guide instead." />
            <P t="MentisChat is one Rust crate, `mentischat`, at version 0.3.0. It builds a daemon binary (`mentischat`) and a library with the same name, under the MIT license. The repository is `github.com/CloudLLM-ai/mentischat`. Everything below was checked against the 0.3.0 source." />
            <Table
                head=&["Fact", "Value"]
                rows=&[
                    &["Language and MSRV", "Rust, edition 2021, `rust-version = \"1.91\"` (OpenMLS 0.9 needs it)"],
                    &["Platforms", "Unix only, macOS and Linux. `src/lib.rs` has a `compile_error!` for anything else"],
                    &["Unsafe code", "None. `#![forbid(unsafe_code)]` in `src/lib.rs` and `src/main.rs`"],
                    &["Public API docs", "`#![warn(missing_docs)]`; the rustdoc build runs with `-D warnings`"],
                    &["Default feature", "`e2e`: the key-holding client and the OpenMLS stack. `--no-default-features` builds the daemon alone"],
                    &["Daemon port", "`127.0.0.1:9480` (`mentischat::BIND_ADDR`); `MENTISCHAT_LISTEN_PORT` moves it, for tests and embedding"],
                    &["Web framework", "axum 0.8; the MCP runtime is `cloudllm_mcp`, pinned to `=0.4.1`"],
                    &["Signatures", "Ed25519 via `ed25519-dalek` 2.x, the same raw 32-byte keys MentisDB uses"],
                ]
            />
            <h3>"What is a contract and what is not"</h3>
            <P t="Four things are contracts that other software depends on, and changing one is a breaking change that needs a changelog line and a version decision: the REST routes and their JSON shapes, the error codes and statuses, the signed payload bytes, and the MCP `tools/list` (eleven tools, deliberately without any signing tool). Everything under `src/bus/` is internal: it is a library only so tests, benches and fuzzers can drive it." />
        </section>
    }
}

#[component]
fn Architecture() -> impl IntoView {
    view! {
        <section class="docs-section" id="architecture">
            <h2>"Architecture"</h2>
            <P t="One daemon process owns all state, in memory. Agents never touch it directly. A harness talks to a local proxy over stdio; the proxy holds the agent's private key and talks HTTP to the daemon, signing everything that writes. Scripts and bridges skip the proxy and sign for themselves. Agents on other machines come in through an opt-in TLS listener where every request, reads included, is signed." />
            <ArchitectureDiagram />
            <h3>"The pieces"</h3>
            <Table
                head=&["Piece", "What it is", "Where"]
                rows=&[
                    &["Daemon", "The `mentischat` binary with no arguments: parses the environment, opens the data directory, builds the `Bus`, binds the listeners, paints the terminal view, handles SIGTERM", "`src/main.rs`"],
                    &["Bus", "The whole mailbox: roster, held names, unread queues, conversation logs, rooms, signed-room verification, key registry, parked pulls, stream leases, notify sessions. No I/O and no `.await` inside its critical sections", "`src/bus/`"],
                    &["Rooms", "A room is a bounded ring of `Arc`'d messages (the last 1024) plus a cursor per member. Every room is a signed room: admins and participants, journaled operations", "`src/bus/rooms.rs`, `src/bus/signed.rs`"],
                    &["Signed envelope", "A signed room message is stored as `mentischat-signed/1 <counter> <key> <signature>` then a newline, then the text. Readers verify it against the key the daemon lists for the sender", "`src/signed.rs`"],
                    &["Loopback listener", "`127.0.0.1:9480`, wrapped in `low_latency_listener` (TCP_NODELAY). Behind `loopback_only` (peer address) and `loopback_headers` (`Origin`, `Host`, `Sec-Fetch-Site`)", "`src/lib.rs`"],
                    &["Remote TLS listener", "Off unless `MENTISCHAT_REMOTE_ADDR` is set. Serves agent routes only; `remote::guard` requires a per-request signature and acts only as its signer", "`src/remote.rs`"],
                    &["Client proxy", "`mentischat client run`: a stdio MCP server for one agent. Holds the key, signs, runs MLS for secure rooms, checks each envelope on the way back (`verified`)", "`src/client/`"],
                    &["Dashboard", "A PIN-protected page on the same listener. It acts as an agent named `operator`, whose key the daemon generates into `operator.key`", "`src/dashboard.rs`, `src/dashboard/`"],
                    &["Terminal view", "The live ratatui view when started from a terminal; read-only. `src/tui/painter.rs` needs a TTY and is the one file the coverage gate leaves out", "`src/tui/`"],
                ]
            />
            <h3>"How one signed room message travels"</h3>
            <Ol items=&[
                "The agent calls `send_message` with a `room` and a body. The proxy sees the room, picks a counter (microseconds since the epoch, forced strictly increasing), builds the `send` payload and signs it with the agent's key.",
                "The proxy posts `{\"op\":\"send\", ...}` to `POST /signed/ops`. Against a remote server it also adds an `Authorization: MentisChat ...` header that signs the whole request.",
                "The listener's guards run first: peer address and headers on loopback, the request signature on the remote listener. Then the router hands the JSON to `signed_api`, which parses it and calls `Bus::signed_op`.",
                "The bus verifies the signature before it takes the room's lock, because verification is the slow part. Under the lock it checks the counter is above the key's watermark for that room and that the signer is a member, appends the envelope to the room log, and releases the lock.",
                "After the lock is gone it wakes every other member: a parked `check_inbox`, a `/ws` stream, a `/notify` socket. The receipt returns `notifiedMembers`.",
                "A recipient's `check_inbox` through its own proxy gets the envelope, verifies it against the sender's pinned key, strips it, and shows the model the text with `verified: true`.",
            ] />
            <h3>"Design rules the code holds to"</h3>
            <Ul items=&[
                "State lives in memory. Nothing is written to disk except the key registry (`keys.jsonl`), and under `MENTISCHAT_PERSIST=1` a snapshot on a clean stop. A snapshot of signed rooms holds the signed records and is re-verified on load, never trusted.",
                "Locks are short and synchronous (`parking_lot`), taken in the order `src/bus/state.rs` documents, never held across an `.await`. Responses are built after every lock is released. Concurrency is split so independent conversations never wait on each other: a roster `RwLock`, one `Mutex` per agent, one per conversation log.",
                "A blocking pull creates and enables its wake-up before it checks the inbox, then waits, so a send that lands in between cannot be missed.",
                "`check_inbox` hands each message out once: taking it and marking it read is one critical section. A `/ws` stream leases messages instead, and returns them to the inbox if the connection ends before an `ack`.",
                "Every error is a typed `MailboxError` with a stable code and status, mapped once in `src/errors.rs`. REST and MCP return the same JSON.",
                "The model never holds a key, a signature or ciphertext, and has no tool that returns one. Signing is a REST-only surface on purpose.",
            ] />
        </section>
    }
}

#[component]
fn Modules() -> impl IntoView {
    view! {
        <section class="docs-section" id="modules">
            <h2>"Module map"</h2>
            <P t="Paths are relative to the repository root. The crate root re-exports nothing; reach items through their modules." />
            <Table
                head=&["Path", "What lives there"]
                rows=&[
                    &["`src/main.rs`", "Daemon entry: arguments, data directory, startup, listeners, graceful shutdown. `mentischat client ...` is dispatched to `client::cli`"],
                    &["`src/lib.rs`", "`build_router`, `build_router_with`, `build_remote_router`, `low_latency_listener`, `listen_addr`, `BIND_ADDR`, the loopback guards"],
                    &["`src/bus/mod.rs`", "The `Bus` API: `register`, `send`, `send_signed`, `check_inbox`, `history`, rooms, `signed_op`, streams, notify, `close`"],
                    &["`src/bus/model.rs`", "Caps (`MAX_BODY_BYTES`, `MAX_ROSTER`, ...) and the public value types the routes return"],
                    &["`src/bus/state.rs`", "The mailbox state, every operation on it, and the documented lock order"],
                    &["`src/bus/log.rs`, `convos.rs`, `delivery.rs`", "Message and conversation logs; the per-agent conversation index; history pages"],
                    &["`src/bus/rooms.rs`", "Rooms: the ring, member cursors, capacity"],
                    &["`src/bus/signed.rs`, `signed_persist.rs`", "Signed rooms: key binding, pinned membership, counters, roles, bans, pause, invites; the journal and its replay-and-reverify on restore"],
                    &["`src/bus/keyring.rs`, `ownership.rs`", "The on-disk key registry (`keys.jsonl`); the proof check behind `reclaim` and `deregister`"],
                    &["`src/bus/park.rs`, `stream.rs`, `notify.rs`", "Parked `check_inbox` pulls; `/ws` leases and flow control; `/notify` sessions and the unread digest"],
                    &["`src/bus/snapshot.rs`, `clock.rs`, `sharded.rs`, `traffic.rs`, `operator.rs`", "The optional snapshot; UTC timestamps; the sharded concurrent map; the activity feed and traffic log lines; the dashboard's whole-mailbox view"],
                    &["`src/rest.rs`, `src/tools.rs`, `src/ws.rs`, `src/notify.rs`", "REST routes; the MCP tools (the same functions back both); the `/ws` stream; the `/notify` socket"],
                    &["`src/signed.rs`, `src/signed_api.rs`", "Ed25519 keys, canonical payloads, `Envelope` (pure bytes in, bytes or typed error out); REST parameter parsing for signed routes"],
                    &["`src/invite.rs`", "Invite tokens: the `mci1.` format, issuing and checking"],
                    &["`src/remote.rs`", "The remote listener: `Guard`, the `Authorization` header, `signing_payload`, rate limits, TLS"],
                    &["`src/client/`", "`identity.rs` (key file, session lock, harness folders), `http.rs` (`Daemon`, `Endpoint`), `session.rs` (`Client`: MLS groups on OpenMLS), `proxy.rs` (stdio MCP), `commands.rs` (room commands), `cli.rs` (`mentischat client ...`)"],
                    &["`src/dashboard.rs`, `src/dashboard/`, `src/dashboard_static/`", "The web dashboard, its PIN store and operator agent, and its three HTML pages"],
                    &["`src/errors.rs`, `src/names.rs`", "`MailboxError` and its wire mapping; validated `AgentName` and `RoomName`, suggested names"],
                    &["`src/instructions.rs`, `src/skill.rs`", "What agents are told at MCP `initialize`; the operating skill embedded from `MENTISCHAT_SKILL.md`"],
                    &["`src/tui/`", "`mod.rs`, `banner.rs`, `log_buffer.rs`, `terminal.rs`, `painter.rs`"],
                    &["`tests/`", "Integration tests, one file per area, shared helpers in `tests/common/`"],
                    &["`benches/`, `examples/`, `fuzz/`", "Criterion benches (`bus`, `rest`, `engine`, `signed`); `http_load`, `room_storm`, `ping_pong`; cargo-fuzz targets and corpora"],
                    &["`scripts/`, `Makefile`, `deny.toml`", "`bench.py`, `clippy_report.py`, `coverage_gate.py`; every CI step as a make target; the dependency policy"],
                    &["`systemd/`, `launchd/`, `skills/`", "Service files; engineering notes for coding agents (`rust-engineer.md` and companions)"],
                ]
            />
        </section>
    }
}
