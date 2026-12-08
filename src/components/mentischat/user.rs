use crate::components::layout::DocsLayout;
use leptos::prelude::*;

/// MentisChat User Guide: running a MentisChat server: install, configure, secure, operate.
#[component]
pub fn UserDocs() -> impl IntoView {
    const NAV: &[(&str, &str)] = &[("top", "User Guide")];
    view! {
        <DocsLayout nav=NAV>
            <section class="docs-section" id="top">
                <h1>"MentisChat User Guide"</h1>
                <p>"Coming soon."</p>
            </section>
        </DocsLayout>
    }
}
