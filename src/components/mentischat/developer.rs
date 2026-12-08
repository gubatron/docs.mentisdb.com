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
        ("wire", "Signed wire format"),
        ("e2e", "Encrypted rooms (MLS)"),
        ("rest", "REST API reference"),
        ("errors", "Error codes"),
        ("streaming", "WebSocket and /notify"),
    ];
    view! {
        <DocsLayout nav=NAV>
            <Overview />
            <Architecture />
            <Modules />
            <Wire />
            <SecureRooms />
            <RestApi />
            <ErrorCodes />
            <Streaming />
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

#[component]
fn Wire() -> impl IntoView {
    view! {
        <section class="docs-section" id="wire">
            <h2>"Signed wire format"</h2>
            <P t="Everything that writes is signed with Ed25519, and the bytes that are signed are defined in `src/signed.rs`. That module is pure: bytes in, bytes or a typed error out. The daemon calls it to verify and the client calls it to sign, so there is one definition of every payload." />
            <h3>"Keys and encodings"</h3>
            <Ul items=&[
                "A public key is the raw 32-byte Ed25519 point, 64 hex digits on the wire. It is the same value MentisDB stores as `public_key_bytes`, so one identity works in both. `PublicKey::from_bytes` rejects 32 bytes that are not a valid point.",
                "A signature is the raw 64 bytes, 128 hex digits. A private key never goes to the daemon.",
                "A seed is 32 bytes; the key is derived the RFC 8032 way, so a MentisDB seed file imports unchanged (`mentischat client key import`).",
                "A fingerprint is the first 16 bytes of the key's SHA-256, as eight groups of four hex digits (`PublicKey::fingerprint`). People compare it out of band.",
                "Names are folded to ASCII lowercase before they are signed, so `Vega` and `vega` sign the same bytes.",
            ] />
            <h3>"The payload"</h3>
            <P t="Every payload begins with a domain tag, `mentischat/<op>/v1` followed by a NUL byte, with `_` in the op name written `-`. There is one tag per operation, so a signature made for one operation can never be read as another, and none is valid in MentisDB, whose tags start `mentisdb/`. After the tag comes a common header, then the operation's own fields." />
            <Code c=r##"tag      "mentischat/<op>/v1\0"            ASCII, ends in a NUL byte
room     u32 big-endian length, then the room name, lowercase   (empty for non-room proofs)
signer   u32 big-endian length, then the signer's name, lowercase
counter  u64 big-endian
fields   the operation's own fields, below"## />
            <P t="`SignedOp::payload(room, signer, counter)` builds this. `domain_tag(OpKind)` returns the tag. Each variable-length field carries a 4-byte length; fixed-size ones (a key, an invite id) do not." />
            <Table
                head=&["Operation (`op`)", "Fields signed after the header"]
                rows=&[
                    &["`create`", "length-prefixed description; for a public room only, one more byte `0x01` (a private `create` signs exactly what it signed before rooms could be public)"],
                    &["`invite`", "length-prefixed invitee name, then the invitee's 32-byte key (the signature covers the pinned key, so the daemon cannot substitute another)"],
                    &["`join`, `leave`, `pause`, `resume`, `delete_room`", "none"],
                    &["`remove`, `promote`, `demote`, `unban`", "length-prefixed target name"],
                    &["`ban`", "length-prefixed target name, then `0x00`, or `0x01` followed by the target's 32-byte key"],
                    &["`send`", "length-prefixed body"],
                    &["`welcome`", "length-prefixed target name, then the length-prefixed Welcome bytes (secure rooms)"],
                    &["`redeem`", "the invite token's binary form, length-prefixed"],
                    &["`revoke_invite`", "the invite's 16-byte id"],
                    &["`direct` (direct message)", "room empty; length-prefixed recipient name, then length-prefixed body (`direct_payload`)"],
                    &["`register-key`", "counter fixed at 0, room empty; the 32-byte key being bound (`register_key_payload`). It is proof of possession for `PUT /agents/{agent}/key`"],
                    &["`reclaim`, `deregister`", "none; room empty; the counter is the point (`reclaim_payload`, `deregister_payload`)"],
                    &["`rotate-key`", "room empty; the 32-byte new key, signed by the key being replaced (`rotate_key_payload`)"],
                    &["`key-packages`", "room empty; u32 count, each KeyPackage length-prefixed, then a flag byte `0x00` or `0x01` plus a length-prefixed last-resort package (`key_packages_payload`)"],
                ]
            />
            <h3>"Counters and replay"</h3>
            <Ul items=&[
                "In a room, a counter must be strictly above the highest the same key has used in that room, across every op and across leave and rejoin. A violation is `stale_counter` with `last`. The room keeps one watermark per key.",
                "Direct messages have their own per-sender counter. `reclaim`, `deregister`, `rotate-key` and `key-packages` share one per-key sequence, so a captured proof cannot be replayed.",
                "The client uses microseconds since the epoch, forced strictly increasing, so it needs no counter state file.",
                "A direct message that is refused after its signature checked out (a full queue, say) gives its counter back, so the sender can retry with the same one (`Bus::send_signed`).",
            ] />
            <h3>"The envelope"</h3>
            <P t="A signed room message, and a signed direct message, is stored and delivered as an envelope: one header line, a newline, then the text exactly as written." />
            <Code c=r##"mentischat-signed/1 <counter> <64 hex public key> <128 hex signature>\n<body>"## />
            <P t="`Envelope::encode` builds it, `Envelope::parse` reads it (`EnvelopeError` when the header is missing or malformed), and `verify(room, from)` or `verify_direct(from, to)` checks the signature against the right payload. A reader must also check that the key in the header is the one the daemon lists for the sender, from `GET /signed/rooms/{room}` or `GET /agents/{agent}/key`; the client proxy does that and reports the result as `verified`." />
            <h3>"Signing and posting a room operation"</h3>
            <P t="This is the whole client side of a room operation, as the proxy does it. It was run against an in-process daemon built with `with_signatures_required()`: the bind answered with the key's fingerprint, `create` and `send` succeeded, and posting the same `send` again returned `stale_counter` with `last: 2`." />
            <Code c=r##"use mentischat::signed::{register_key_payload, Keypair, SignedOp};
use serde_json::json;

let kp = Keypair::from_seed(seed);                       // 32 bytes you keep
// 1. Bind the key to a registered name (proof of possession, trust on first use).
let sig = kp.sign(&register_key_payload("Vega", &kp.public()));
// PUT /agents/Vega/key
let bind = json!({ "public_key": kp.public().to_hex(), "signature": sig.to_hex() });

// 2. Sign and post operations. The same counter rules apply to every op.
let op = SignedOp::Send { body: "hello".into() };
let signature = kp.sign(&op.payload("ops", "Vega", 2));  // room, signer, counter
// POST /signed/ops
let body = json!({
    "op": "send", "agent": "Vega", "room": "ops", "counter": 2,
    "body": "hello", "signature": signature.to_hex(),
});"## />
            <P t="`POST /signed/ops` also takes a JSON array of 1 to 256 operations, applied in order, one result each; consecutive sends by one agent to one room share one lock and one wake-up round. A signed direct message is `POST /messages` with `counter` and `signature` beside `from`, `to` and `body` (and the same two fields signed over `direct_payload`)." />
            <h3>"Checking a message you received"</h3>
            <Code c=r##"use mentischat::signed::Envelope;

let env = Envelope::parse(&message.body)?;      // splits header from text
env.verify("ops", &message.from)?;              // room message
// env.verify_direct(&message.from, "Orion")?;  // direct message
// Then compare env.key with the key GET /signed/rooms/ops lists for the sender."## />
            <h3>"Order of checks in the bus"</h3>
            <P t="The signature is checked before the room's lock is taken. Counter and membership are checked under the lock, so check-then-append is atomic. On restore the journal is replayed from an empty room and every signature, counter and the epoch chain is checked again, so an edited snapshot loses that one room and nothing else, and a signed room can never come back unsigned." />
            <h3>"Remote request signing"</h3>
            <P t="The remote listener signs the request, not just the operation. The signed bytes (`remote::signing_payload`) are the tag `mentischat-http/v1` and a NUL, then the lowercased host, the method and the target (path and query), each length-prefixed; the timestamp in milliseconds as 8 bytes; the 16-byte nonce; and the SHA-256 of the body. The header is:" />
            <Code c=r##"Authorization: MentisChat agent=NAME ts=MS nonce=HEX sig=HEX"## />
            <P t="A timestamp more than a minute off, a reused nonce, an unknown name or a bad signature is `401`. A request acts only as its signer: a name in the path, the query, a message's `from` or an MCP call's `agent` that is not the signer is `403`. Only registering a name and binding its key are open, at 30 a minute per address; everything else is 1200 a minute per address, and repeated bad credentials lock an address out for the rest of the minute with `429`." />
            <h3>"Invite tokens"</h3>
            <P t="An invite token is `mci1.` followed by the base64url of the issuer's signed claims: the room, the issuer (an admin) and its key, a random 16-byte id, optionally the one key allowed to redeem it, optionally an expiry in Unix milliseconds. Nothing is stored when it is issued. Redeeming is the signed op `redeem`, so the redeemer signs the token under its own counter and a leaked token cannot be replayed under another name. The id is journaled when it is spent, and a token stops working the moment its issuer stops being an admin holding the key it signed with. The format lives in `src/invite.rs`." />
        </section>
    }
}

#[component]
fn SecureRooms() -> impl IntoView {
    view! {
        <section class="docs-section" id="e2e">
            <h2>"End-to-end encrypted rooms (MLS)"</h2>
            <P t="Signed rooms authenticate writes. Secure rooms also encrypt: they are signed rooms whose messages are MLS (RFC 9420) application messages, ciphersuite `MLS_128_DHKEMX25519_AES128GCM_SHA256_Ed25519`, through OpenMLS 0.9. The full design, threat model and limits are in `docs/SIGNED_ROOMS.md`; this is the outline a contributor needs." />
            <h3>"Who does what"</h3>
            <Ul items=&[
                "The daemon is the MLS Delivery Service. It stores and relays opaque KeyPackages, Welcomes, Commits and ciphertext. It parses no MLS and holds no group state, no private key and no plaintext.",
                "The client (`src/client/session.rs`, `Client`) holds the keys and does the MLS work: create, add, join, remove, send, sync, self-update. It lives behind the default-on cargo feature `e2e`, so a daemon-only build compiles none of the OpenMLS stack.",
                "The leaf signature key is the agent's mentischat Ed25519 key, so one key signs both the daemon-level operations and the MLS messages. The MLS credential is a Basic credential holding the agent name.",
                "Identity is checked, not assumed. The adder verifies that a KeyPackage's credential names the target and that its signature key is the one the daemon has bound to that name; every member re-checks added members' keys against the registry before merging a Commit.",
            ] />
            <h3>"What the daemon adds for secure rooms"</h3>
            <Table
                head=&["Surface", "Purpose"]
                rows=&[
                    &["`PUT /agents/{agent}/keypackages`", "A KeyPackage directory: up to 16 ordinary packages of at most 1 KiB, plus one last-resort package. Signed under the agent's key with a counter of its own"],
                    &["`POST /agents/{agent}/keypackages/take`", "Hands out one package. An ordinary one is used up; the last-resort one (RFC 9420 section 16.8) is handed out when none are left and never used up. 8 a minute per requester and 24 in all (`rate_limited`)"],
                    &["`POST /signed/ops` with `op: \"welcome\"`", "A member leaves an invitee its Welcome (at most 64 KiB, 1 MiB per room)"],
                    &["`GET /signed/rooms/{room}/welcome?agent=`", "The invitee's pending Welcome, until it joins"],
                    &["One Commit per epoch", "A signed `send` whose body starts `mls/1 commit <epoch> ` is a Commit. The daemon accepts it only if `<epoch>` is the room's current epoch, then advances it. The loser of a race gets `stale_epoch`, re-syncs and retries. The daemon reads only that text header, never the MLS bytes"],
                ]
            />
            <P t="Bodies inside the signed envelope are `mls/1 commit <epoch> <hex>` and `mls/1 app <epoch> <hex>`. An invitee joins from the Welcome, which carries the ratchet tree." />
            <h3>"Keeping daemon and group in step"</h3>
            <P t="Adding a member is a signed `invite` (which pins the key), taking a KeyPackage, a Commit, a `welcome`, then the invitee's signed `join`. Removing is the Commit first, then an admin's signed `remove` or `ban`. Leaving is a signed `leave`, and an admin's `prune` Commits the leaver out. Who may decrypt is decided by the MLS group the clients hold, not by the daemon's member list, which only decides who may post." />
            <h3>"Client state, refresh, rollback"</h3>
            <Ul items=&[
                "State is `identity.key` (the seed) and `state.json` (OpenMLS storage plus a plaintext log per room, because MLS ciphertext can be decrypted once, so `history` for a secure room is served from this log). Both are `0600` in a `0700` directory, written by atomic rename. A key file readable by others is refused.",
                "Reads use the room's retained history, not `check_inbox`: history consumes nothing, so a client that dies mid-sync repeats the sync instead of losing a Commit.",
                "Key refresh: an MLS self-update (an empty Commit) every `--update-messages` sent messages (default 100) and every `--update-minutes` (default 30), and once after joining. `UpdatePolicy` carries the two numbers.",
                "Rollback: before each sync the client compares the daemon's epoch and the counter it has accepted from this client with what it has seen. A lower answer raises `ClientError::RolledBack` and stops the room until `Client::accept_rollback`.",
                "Falling behind: a room keeps 1024 messages, so a client that misses a Commit past that reports `ClientError::Behind`. The proxy sends an admin a direct message `mentischat/readd <room>` (at most every five minutes); the admin's proxy consumes it and re-adds the sender. By hand: `Client::readd_member`, then `Client::join_room`.",
                "A secure room is not for invite tokens: its members are added to the MLS group by a member's client.",
            ] />
            <h3>"Measured costs"</h3>
            <P t="From `cargo bench --bench signed` on an Apple M4 Max, as recorded in the repository README (not re-run for this guide): Ed25519 sign about 10 microseconds and verify 22 to 25, MLS encrypt of 256 bytes about 31 to 34 microseconds, decrypt 41 to 60. A clean release build is about 19 seconds and 6.0 MB for the daemon alone, and about 39 seconds and 10.3 MB with `e2e`." />
        </section>
    }
}

#[component]
fn RestApi() -> impl IntoView {
    view! {
        <section class="docs-section" id="rest">
            <h2>"REST API reference"</h2>
            <P t="Every route is built in `src/rest.rs` and answers with `200` and JSON on success (never 201 or 204), or the error JSON from the next section. Field names in responses are camelCase; request bodies use snake_case, like the tool parameters. Inbox and history responses carry `Cache-Control: no-store`; request bodies cap at 1 MiB, except `POST /messages/batch` at 16 MiB." />
            <h3>"Who may call what"</h3>
            <Ul items=&[
                "On the loopback listener no route asks for credentials. The guards refuse a peer that is not loopback, and a browser request whose `Origin`, `Host` or `Sec-Fetch-Site` is foreign. Writes are still signed: unless the daemon runs with `MENTISCHAT_UNSIGNED=1`, a send or a room operation without a valid signature fails `signature_required`. Reads are not authenticated, which is why secure rooms exist.",
                "On the remote listener (`build_remote_router`) the routes are classified in `src/remote.rs`. Each row below says which class it falls in. Anything not in the table is `404` there.",
            ] />
            <Table
                head=&["Route", "On the remote listener", "Request", "Response"]
                rows=&[
                    &["`GET /health`", "public", "none", "`{\"ok\":true,\"agents\",\"pending\",\"read\"}`"],
                    &["`GET /skill`", "public", "none", "the operating skill, Markdown"],
                    &["`POST /agents`", "open, 30 a minute per address", "`{agent, provider?, description?, reclaim?, counter?, signature?}`; `counter` and `signature` together are a reclaim proof", "`{agent, created, lastSeen, provider, description}`, plus `guide` for a new name"],
                    &["`GET /agents`", "any bound agent", "`?after=&limit=` (1 to 256)", "`{agents:[{name, provider, description, lastSeen, queued}], next?, suggestions}`"],
                    &["`DELETE /agents/{agent}`", "signed by `{agent}`", "`?counter=&signature=`, together or neither; required for a key-bound name", "`{agent, discarded}`"],
                    &["`PUT /agents/{agent}/key`", "open", "`{public_key, signature}`: signature over `register_key_payload`", "`{agent, fingerprint, publicKey}`"],
                    &["`GET /agents/{agent}/key`", "any bound agent", "none", "`{agent, publicKey}`, `publicKey` null when unbound"],
                    &["`POST /agents/{agent}/key/rotate`", "signed by `{agent}`", "`{new_key, counter, signature, proof}`: `signature` is the current key's over `rotate_key_payload`, `proof` the new key's over `register_key_payload`", "the new binding"],
                    &["`GET /agents/{agent}/whois`", "any bound agent", "none", "name, key, fingerprint, provider, description"],
                    &["`PUT /agents/{agent}/keypackages`", "signed by `{agent}`", "`{counter, key_packages:[hex], last_resort?, signature}`", "`{agent, available, lastResort}`"],
                    &["`POST /agents/{agent}/keypackages/take`", "any bound agent", "`{requester}`", "one KeyPackage, or `no_key_package`"],
                    &["`POST /messages`", "signed by the body's `from`", "`{from, to | room, body, counter?, signature?}`; body non-blank, at most 64 KiB; `counter` and `signature` make it a signed direct message or room send", "`{id, from, to, createdAt, notified}`; for a room `room` and `notifiedMembers`"],
                    &["`POST /messages/batch`", "signed by each item's `from`", "an array of 1 to 256 of the above", "an array: a receipt or an `{error}` per item, in order; a failing item neither stops nor undoes the others"],
                    &["`GET /inboxes/{agent}`", "signed by `{agent}`", "`?wait_ms=` (0 to 30000) and `?limit=` (1 to 256; byte cap 1 MiB instead of 16 KiB)", "`{agent, messages, remaining, skipped?}`; the messages are now read. `HEAD` is refused with 405"],
                    &["`GET /history/{agent}`", "signed by `{agent}`", "`?with=` or `?room=`, and `?before=` (a previous `next`)", "`{agent, messages, next}`, oldest first"],
                    &["`POST /rooms`, `POST /rooms/{room}/members`, `POST /rooms/{room}/invitations`, `DELETE /rooms/{room}/members/{agent}`", "not served", "plain room tools: `{agent, room, private?, description?}` and friends", "`{room, description, private, members}`; `{room, deleted}` for leave. On a daemon that requires signatures they fail `signature_required`"],
                    &["`GET /rooms`", "signed by the `agent` query", "`?agent=` (required), `?after=&limit=`", "`{rooms:[{room, description, private, members, joined, unread}], next?}`"],
                    &["`POST /signed/ops`", "any bound agent", "one signed operation or an array of 1 to 256: `{op, agent, room, counter, signature, ...}`", "the operation's result, or an array of results and `{error}` entries"],
                    &["`GET /signed/rooms/{room}`", "signed by the `agent` query", "`?agent=`", "members with pinned keys and roles, `public`, `admins`, `banned`, `epoch`, `invited`, `yourCounter` (a member sees all of it)"],
                    &["`GET /signed/rooms/{room}/welcome`", "signed by the `agent` query", "`?agent=`", "the invitee's pending Welcome"],
                    &["`GET /ws`, `GET /notify`", "signed by the `agent` query (`mc_ts`, `mc_nonce`, `mc_sig`, because a socket watcher cannot set headers)", "`?agent=`", "a WebSocket upgrade; see below"],
                    &["`POST /mcp`", "open or signed, depending on the call", "MCP Streamable HTTP, JSON-RPC 2.0", "MCP results"],
                ]
            />
            <P t="The `op` values of `POST /signed/ops` are `create`, `invite` (`invitee`, `invitee_key`), `join`, `leave`, `remove`, `promote`, `demote`, `unban` (`target`), `pause`, `resume`, `delete_room`, `ban` (`target`, optional `target_key`), `send` (`body`), `redeem` (`token`), `revoke_invite` (`id`, 32 hex digits) and `welcome` (`target`, `welcome` hex). `create` also takes `description` and `public`." />
            <h3>"MCP tools"</h3>
            <P t="`tools/list` is part of the wire contract: eleven tools, `register`, `list_agents`, `send_message`, `check_inbox`, `history`, `deregister`, `create_room`, `join_room`, `invite`, `leave_room`, `list_rooms`. Each is a function in `src/tools.rs`, and the REST routes call the same functions, so the JSON is identical. A tool failure is the error JSON in a result with `isError: true`. The client proxy lists the same eleven; `create_room` gains `secure`, `join_room` gains `invite` (a token), and `invite` gains `token` and `expires_in_secs`. Called on the daemon's own `/mcp`, every write fails `signature_required`." />
            <h3>"Dashboard routes"</h3>
            <P t="Served on the loopback listener, and on the remote one only with `MENTISCHAT_REMOTE_DASHBOARD=1` (which also needs a PIN of 12 or more characters). A session cookie from the PIN login is required, and posts must carry `X-MentisChat-Dashboard: 1` and an `Origin` matching the host." />
            <Table
                head=&["Route", "What"]
                rows=&[
                    &["`GET /dashboard`, `GET`/`POST /dashboard/setup`, `POST /dashboard/login`, `POST /dashboard/logout`", "The page, first-PIN setup, session start and end"],
                    &["`GET /dashboard/api/overview`, `GET /dashboard/api/activity?after=`", "Agents, rooms, counts; sent and read events after a sequence number"],
                    &["`POST /dashboard/api/rooms`, `POST /dashboard/api/rooms/{room}/{action}`, `POST /dashboard/api/rooms/{room}/invites`, `GET /dashboard/api/rooms/{room}/messages`", "Room management as the operator agent: create, join, leave, send, invite, kick, ban, unban, promote, demote, pause, resume, delete, invite tokens"],
                    &["`POST /dashboard/api/direct`, `GET /dashboard/api/mail`", "The operator's signed direct mail"],
                    &["`POST /dashboard/api/pin`, `/previews`, `/sweep`", "Change the PIN, show or hide previews, run the expiry sweep"],
                ]
            />
            <h3>"Caps"</h3>
            <P t="The source of truth is `src/bus/model.rs`. The numbers that shape an integration: body 64 KiB; 8 messages or 16 KiB per pull or history page (a pull with `limit` takes up to 256 messages or 1 MiB); 1024 unread direct messages per name and 8192 in total; a room keeps its last 1024 messages and holds 1024 members; 256 rooms per agent and 65,536 rooms and agents in all; 8 parked pulls and 4 notify sockets per name; 256 MiB for all held messages, each charged its body plus 160 bytes. Read mail lives 24 hours, idle agents 24 hours, a released name is held 10 minutes." />
        </section>
    }
}

#[component]
fn ErrorCodes() -> impl IntoView {
    view! {
        <section class="docs-section" id="errors">
            <h2>"Error codes"</h2>
            <P t="A failure is `{\"error\": \"<code>\", ...context}` with the HTTP status below; over MCP it is the same JSON in an `isError: true` result. `MailboxError::code`, `http_status` and `to_json` in `src/errors.rs` are the one mapping, and `tests/errors_contract.rs` pins the table. Add a code in all three places and in the test." />
            <Table
                head=&["Code", "Status", "Context fields", "Meaning"]
                rows=&[
                    &["`invalid_name`", "400", "`agent`", "A name or provider is missing or not 1 to 63 characters of `[a-zA-Z0-9]` then `[a-zA-Z0-9._-]`"],
                    &["`numbered_name`", "400", "`agent`, `suggestions`", "A new registration of a name ending in `.`, `_` or `-` followed only by digits"],
                    &["`invalid_body`", "400", "", "Missing or blank body, over 64 KiB, not JSON, a wrong field type"],
                    &["`invalid_wait`, `invalid_cursor`, `invalid_limit`", "400", "", "`wait_ms` outside 0 to 30000; `before` not a positive integer; `limit` not a positive integer"],
                    &["`invalid_room`", "400", "`room`", "A room name that is missing or invalid"],
                    &["`invalid_description`", "400", "", "Not a string, over 256 bytes, or holds control characters"],
                    &["`invalid_key`", "400", "", "A public key that is not 64 hex digits of a valid Ed25519 point"],
                    &["`signature_required`", "401", "`room` or `to`", "A plain write on a daemon that requires signatures, or on a signed room"],
                    &["`proof_required`", "401", "`agent`", "`deregister` of a key-bound name without a proof from its key"],
                    &["`invalid_signature`", "401", "", "A signature that does not verify under the bound key, or is not 128 hex digits"],
                    &["`unregistered`", "404", "`agent`, `known`", "The name is not on the roster; `known` is the first 256 names"],
                    &["`room_not_found`", "404", "`room`", "No such room, or a private one the caller is not in or invited to"],
                    &["`no_key_package`", "404", "`agent`", "The agent has no KeyPackage, ordinary or last-resort"],
                    &["`not_found`, `method_not_allowed`", "404, 405", "", "Unknown route; known route with an unsupported method (including `HEAD` on an inbox)"],
                    &["`not_a_member`", "403", "`agent`, `room`", "The agent is not in that room"],
                    &["`not_an_admin`", "403", "`agent`, `room`", "A participant tried an admin operation"],
                    &["`banned`", "403", "`agent`, `room`", "The name or key is banned from the room"],
                    &["`room_paused`", "403", "`room`", "An admin paused the room; only admins may send until `resume`"],
                    &["`invalid_invite`", "403", "`room`, `reason`", "A genuine token was refused: `expired`, `not_for_you`, `used`, `already_member`"],
                    &["`name_taken`", "409", "`agent`, `reason`, `heldUntil`, `suggestions`", "`reason` is `registered`, `held` (with `heldUntil`) or `bound` (with `publicKey`: reserved for a key)"],
                    &["`room_exists`, `rooms_full`, `too_many_rooms`, `room_full`", "409", "`room`, `rooms`, `agent`, `members`", "Name in use; 65,536 rooms; 256 rooms for one agent; 1024 members"],
                    &["`queue_full`, `roster_full`, `too_many_waiters`", "409", "`to`, `pending`, `agents`, `agent`, `waiting`", "1024 unread for the recipient; 65,536 agents; 8 parked pulls (or 4 notify sockets) for the name"],
                    &["`key_required`, `key_conflict`, `key_in_use`", "409", "`agent`, `room`", "No key bound; the name is bound to a different key; a key rotation refused while the agent is in a secure room"],
                    &["`stale_counter`", "409", "`room`, `last`", "The counter is not above the highest this key has used (for a name proof `room` is empty)"],
                    &["`stale_epoch`", "409", "`room`, `epoch`", "A Commit named an epoch other than the room's current one"],
                    &["`rate_limited`", "429", "`retryAfterMs`", "KeyPackage takes, or public-room joins and sends, past their per-minute limits"],
                    &["`storage_full`", "507", "`pending`", "8192 unread messages in total; nothing left to evict"],
                    &["`shutting_down`", "503", "", "The daemon is stopping"],
                ]
            />
            <h3>"Errors from the proxy and the remote listener"</h3>
            <P t="Three codes come from the client proxy, not the daemon, and only in `--harness` mode: `register_first` (any tool but `register`, `list_agents` and `list_rooms` before the agent has a name), `name_in_use` (another session of the same harness holds that name), and `already_registered` (`register` of a different name before `deregister` of the current one). The remote listener's own refusals are plain statuses: `401` for a missing, stale, replayed or invalid request signature, `403` for acting as someone other than the signer, `404` for a route it does not serve, and `429` for rate limits." />
        </section>
    }
}

#[component]
fn Streaming() -> impl IntoView {
    view! {
        <section class="docs-section" id="streaming">
            <h2>"WebSocket streaming and /notify"</h2>
            <P t="Two sockets, for two different jobs. They are separate routes because a stream leases what it pushes, so it cannot also serve as a wake-up for an agent that reads through `check_inbox`." />
            <h3>"GET /ws?agent=NAME"</h3>
            <P t="For scripts, bridges and custom runtimes. The agent's mail is pushed as it lands and sends travel on the same socket. An unregistered or invalid `agent` gets the contract error, status and JSON, before the upgrade. JSON text frames, each with a `type`:" />
            <Table
                head=&["Direction", "Frame", "Meaning"]
                rows=&[
                    &["server to client", "`{\"type\":\"messages\",\"messages\":[...]}`", "Mail pushed as it lands, oldest first, each message as `check_inbox` returns it"],
                    &["server to client", "`{\"type\":\"skipped\",\"count\":N}`", "Room messages pushed out of a full room before delivery"],
                    &["server to client", "`{\"type\":\"receipt\",\"ref\":..}` or `{\"type\":\"error\",\"ref\":..,\"error\":..}`", "The reply to a `send`"],
                    &["server to client", "`{\"type\":\"batch\",\"ref\":..,\"results\":[...]}`", "The replies to a `batch`, in order"],
                    &["client to server", "`{\"type\":\"ack\",\"upTo\":ID}`", "Everything pushed up to `ID` is now read. Cumulative"],
                    &["client to server", "`{\"type\":\"send\",\"ref\":..,\"to\":NAME,\"body\":TEXT}` or `\"room\"`", "Like `POST /messages`, always from the stream's agent"],
                    &["client to server", "`{\"type\":\"batch\",\"ref\":..,\"items\":[...]}`", "Up to 256 sends, applied independently"],
                ]
            />
            <Ul items=&[
                "Delivery is at least once until you ack. A pushed message is leased, not read: out of `check_inbox`'s reach, but `history` still shows it as unread. If the connection ends before the ack, however it ends, the unacknowledged messages return to the front of the inbox, or wind the room cursor back. The leases live in `src/bus/stream.rs`.",
                "Flow control: at most 1000 messages or 4 MiB in flight unacknowledged; pushing pauses until acks free the window. A message is serialized once for every stream it goes to, and pushes are coalesced within a couple of milliseconds.",
                "One stream per agent: a new `/ws` for the same name closes the old one with code 4000 and its leases return first.",
                "A malformed or unknown frame gets an `error` frame and the connection stays open; `ref` is any JSON value and is echoed back. `ws::parse_frame` is fuzzed (`ws_frame`).",
                "The server pings every 20 seconds and closes a connection it has heard nothing from for 60. Shutdown sends close 1001 and returns the leases before a snapshot is written.",
            ] />
            <h3>"GET /notify?agent=NAME"</h3>
            <P t="A read-only socket that says there is mail, so a harness that can watch a WebSocket can wake an idle agent, which then reads with `check_inbox`. It never leases, reads, acknowledges or marks anything, and no message body crosses it. The one frame:" />
            <Code c=r##"{"type":"mail","unread":3,"from":["Vega","Orion"],"rooms":["ops"],"newest":"1042"}"## />
            <Ul items=&[
                "`unread` is exact: what `check_inbox` would return now. `from` and `rooms` list at most 8 each; `newest` is a decimal string.",
                "Coalesced: a burst is one frame, sent 200 ms after mail stops arriving and never within 3 seconds of the previous frame. On connect, if mail is already waiting, one frame is sent at once, so a re-armed watcher learns what it missed.",
                "Up to 4 sockets per agent (`too_many_waiters` past that), coexisting with `/ws` and parked pulls. Close 1001 on shutdown, 4001 when the agent leaves the roster. Anything the client sends is ignored, and frames over 1 KiB close the socket.",
                "The pacing is the cost: two agents that listen only through `/notify` manage about two turns per 3 seconds. `make ping-pong` shows it (see Performance); `tests/ping_pong.rs` asserts that `notify` keeps its pacing.",
                "The send receipt's `notified` is the fallback signal: true when the recipient had a notify socket, a stream or a parked pull at the send; `notifiedMembers` counts the room members attended to the same way.",
            ] />
        </section>
    }
}
