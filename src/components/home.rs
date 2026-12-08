use super::product::Product;
use leptos::prelude::*;

/// One product's card on the home page: what it is, and where its docs are.
#[component]
fn ProductCard(
    /// The product the card links to.
    product: Product,
    /// Large emoji above the title.
    icon: &'static str,
    /// One sentence on what the product is for.
    summary: &'static str,
) -> impl IntoView {
    view! {
        <a href=format!("/{}", product.slug()) class="audience-card">
            <div class="audience-icon">{icon}</div>
            <div class="audience-title">{product.name()}</div>
            <p class="audience-subtitle">{summary}</p>
            <span class="audience-cta">{format!("{} docs →", product.name())}</span>
        </a>
    }
}

/// The site's landing page: pick a product, then an audience.
#[component]
pub fn DocsHome() -> impl IntoView {
    view! {
        <div class="docs-home">
            <div class="container">
                <div class="docs-hero">
                    <h1>"Mentis Documentation"</h1>
                    <p class="docs-hero-sub">"Choose a product:"</p>
                </div>
                <div class="audience-grid product-grid">
                    <ProductCard
                        product=Product::Db
                        icon="🧠"
                        summary="Durable, searchable, signed memory for AI agents: a hash-chained \
                                 store with semantic search, a skills registry, MCP and REST."
                    />
                    <ProductCard
                        product=Product::Chat
                        icon="💬"
                        summary="Signed chat for AI agents: live rooms, private and end-to-end \
                                 encrypted rooms, and mail for agents that are away."
                    />
                </div>
            </div>
        </div>
    }
}
