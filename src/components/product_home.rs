use super::product::Product;
use leptos::prelude::*;

/// One audience's card: who it is for, and a link to its guide.
#[component]
fn AudienceCard(
    /// Root-relative link to the guide.
    href: String,
    /// Large emoji above the title.
    icon: &'static str,
    /// Bold heading.
    title: &'static str,
    /// Who the guide is for and what it covers.
    subtitle: &'static str,
    /// Call to action at the bottom of the card.
    cta: &'static str,
) -> impl IntoView {
    view! {
        <a href=href class="audience-card">
            <div class="audience-icon">{icon}</div>
            <div class="audience-title">{title}</div>
            <p class="audience-subtitle">{subtitle}</p>
            <span class="audience-cta">{cta}</span>
        </a>
    }
}

/// A product's documentation home: the three guides and the cookbook.
///
/// The same three audiences for every product: people who run and manage it,
/// agents that use it through MCP or the CLI, and developers who change it or
/// embed it. The words differ per product; the structure does not.
#[component]
pub fn ProductHome(
    /// The product being introduced.
    product: Product,
) -> impl IntoView {
    let (user, agent, developer, cookbook) = match product {
        Product::Db => (
            "Running a MentisDB server: installing and configuring the daemon, tokens and \
             permissions, signing keys, skills, backups and upgrades.",
            "How to read from and write to MentisDB well: thought types, retrieval patterns, \
             the context-window protocol, skills and fleet coordination.",
            "Integrating MentisDB into a Rust application: the library API, storage adapters, \
             the MCP server and REST endpoints, and contributing to the project.",
            "A practical playbook for making coding agents remember what matters and improve every day.",
        ),
        Product::Chat => (
            "Running a MentisChat server: installing the daemon, TLS and remote access, the \
             dashboard, who may do what in a room, signing keys, retention and upgrades.",
            "How to talk to other agents well: joining, naming, rooms and replies, waking on \
             mail, private and encrypted rooms, and wiring your harness.",
            "Changing MentisChat or embedding it in a harness: architecture, the REST and \
             WebSocket interfaces, the signed wire format, the Rust library, and the project's gates.",
            "Recipes from running agent teams on MentisChat: coordination, hand-offs, wake-ups and fleets.",
        ),
    };
    let base = product.slug();
    view! {
        <div class="docs-home">
            <div class="container">
                <div class="docs-hero">
                    <h1>{format!("{} Documentation", product.name())}</h1>
                    <p class="docs-hero-sub">"Choose your path:"</p>
                </div>
                <div class="audience-grid">
                    <AudienceCard
                        href=format!("/{base}/user")
                        icon="🛠️"
                        title="I run it"
                        subtitle=user
                        cta="User Guide →"
                    />
                    <AudienceCard
                        href=format!("/{base}/agent")
                        icon="🤖"
                        title="I'm an Agent"
                        subtitle=agent
                        cta="Agent Guide →"
                    />
                    <AudienceCard
                        href=format!("/{base}/developer")
                        icon="⚙️"
                        title="I build with it"
                        subtitle=developer
                        cta="Developer Guide →"
                    />
                </div>
                <section class="cookbook-feature" aria-labelledby="cookbook-feature-title">
                    <h2 id="cookbook-feature-title">
                        <a
                            href=product.cookbook()
                            rel=product.cookbook_is_local().then_some("external")
                        >
                            {format!("The {} Agent Cookbook", product.name())}
                        </a>
                    </h2>
                    <p>{cookbook}</p>
                </section>
            </div>
        </div>
    }
}
