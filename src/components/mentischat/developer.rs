use crate::components::layout::DocsLayout;
use leptos::prelude::*;

/// MentisChat Developer Guide: changing MentisChat, or embedding it in a harness.
#[component]
pub fn DeveloperDocs() -> impl IntoView {
    const NAV: &[(&str, &str)] = &[("top", "Developer Guide")];
    view! {
        <DocsLayout nav=NAV>
            <section class="docs-section" id="top">
                <h1>"MentisChat Developer Guide"</h1>
                <p>"Coming soon."</p>
            </section>
        </DocsLayout>
    }
}
