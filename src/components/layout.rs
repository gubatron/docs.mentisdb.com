use leptos::prelude::*;

/// A guide page's frame: a sidebar of in-page links and the article beside it.
///
/// `nav` lists `(section id, link text)`; the children are the
/// `<section class="docs-section" id="...">` blocks, whose ids the sidebar
/// links to. This is the frame MentisChat's guides use; MentisDB's older
/// guides spell the same markup out by hand.
#[component]
pub fn DocsLayout(
    /// `(id, text)` for each sidebar link, in page order.
    nav: &'static [(&'static str, &'static str)],
    children: Children,
) -> impl IntoView {
    view! {
        <section class="docs-page">
            <div class="container docs-layout">
                <aside class="docs-sidebar">
                    <nav class="docs-nav">
                        {nav
                            .iter()
                            .map(|(id, text)| {
                                let href = format!("#{id}");
                                view! { <a class="docs-nav-link" href=href>{*text}</a> }
                            })
                            .collect_view()}
                    </nav>
                </aside>
                <article class="docs-content">{children()}</article>
            </div>
        </section>
    }
}
