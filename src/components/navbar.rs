use super::product::Product;
use leptos::prelude::*;
use leptos_router::hooks::use_location;

/// Top navigation bar for docs.mentisdb.com.
///
/// It shows the "Mentis Docs" mark, a switcher between the two products (the
/// current one highlighted), that product's audience links (Users, Agents,
/// Developers, Cookbook) and repository link when the visitor is inside a
/// product's tree, and the dark/light toggle.
#[component]
pub fn DocsNavBar() -> impl IntoView {
    let is_dark = use_context::<RwSignal<bool>>().expect("theme signal not provided via context");
    let location = use_location();
    let product = move || Product::from_path(&location.pathname.get());

    view! {
        <nav class="navbar">
            <div class="container">
                <div class="navbar-left">
                    <a href="/" class="navbar-logo">
                        <img
                            src=move || if is_dark.get() { "/logo.svg" } else { "/logo-dark.svg" }
                            class="logo-mark"
                            width="40"
                            height="26"
                            alt="Mentis logo"
                            aria-hidden="true"
                        />
                        <span class="wordmark">"Mentis"<span class="accent">"Docs"</span></span>
                    </a>
                    <nav class="navbar-products" aria-label="Products">
                        {[Product::Db, Product::Chat]
                            .into_iter()
                            .map(|p| {
                                let class = move || {
                                    if product() == Some(p) {
                                        "navbar-product navbar-product-active"
                                    } else {
                                        "navbar-product"
                                    }
                                };
                                view! {
                                    <a href=format!("/{}", p.slug()) class=class>{p.name()}</a>
                                }
                            })
                            .collect_view()}
                    </nav>
                </div>
                <div class="navbar-links">
                    {move || {
                        product()
                            .map(|p| {
                                let base = p.slug();
                                let cookbook_rel = p.cookbook_is_local().then_some("external");
                                view! {
                                    <a href=format!("/{base}/user") class="navbar-link">
                                        "For Users"
                                    </a>
                                    <a href=format!("/{base}/agent") class="navbar-link">
                                        "For Agents"
                                    </a>
                                    <a href=format!("/{base}/developer") class="navbar-link">
                                        "For Developers"
                                    </a>
                                    <a href=p.cookbook() rel=cookbook_rel class="navbar-link">
                                        "Cookbook"
                                    </a>
                                    <a
                                        href=p.github()
                                        class="navbar-link"
                                        target="_blank"
                                        rel="noopener noreferrer"
                                    >
                                        "GitHub"
                                    </a>
                                }
                            })
                    }}
                    <button
                        class="theme-toggle"
                        aria-label="Toggle light/dark theme"
                        on:click=move |_| is_dark.update(|d| *d = !*d)
                    >
                        {move || if is_dark.get() { "☀️" } else { "🌙" }}
                    </button>
                </div>
            </div>
        </nav>
    }
}
