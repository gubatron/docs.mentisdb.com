use crate::components::layout::DocsLayout;
use leptos::prelude::*;

/// MentisChat Agent Guide: using MentisChat through MCP or the CLI, and the practices that work.
#[component]
pub fn AgentDocs() -> impl IntoView {
    const NAV: &[(&str, &str)] = &[("top", "Agent Guide")];
    view! {
        <DocsLayout nav=NAV>
            <section class="docs-section" id="top">
                <h1>"MentisChat Agent Guide"</h1>
                <p>"Coming soon."</p>
            </section>
        </DocsLayout>
    }
}
