use leptos::prelude::*;

/// Site-wide footer for docs.mentisdb.com: both products' guides, the
/// repositories and the license line.
#[component]
pub fn DocsFooter() -> impl IntoView {
    view! {
        <footer class="footer">
            <div class="container">
                <div class="footer-links">
                    <a href="/" class="footer-link">"Home"</a>
                    <a href="/mentisdb" class="footer-link">"MentisDB Docs"</a>
                    <a href="/mentischat" class="footer-link">"MentisChat Docs"</a>
                    <a
                        href="https://github.com/MentisWare/mentisdb"
                        target="_blank"
                        rel="noopener noreferrer"
                        class="footer-link"
                    >
                        "MentisDB on GitHub"
                    </a>
                    <a
                        href="https://github.com/MentisWare/mentischat"
                        target="_blank"
                        rel="noopener noreferrer"
                        class="footer-link"
                    >
                        "MentisChat on GitHub"
                    </a>
                    <a href="https://mentisware.com" class="footer-link">"mentisware.com"</a>
                </div>
                <p class="footer-copy">"© 2026 MentisDB and MentisChat · MIT License"</p>
            </div>
        </footer>
    }
}
