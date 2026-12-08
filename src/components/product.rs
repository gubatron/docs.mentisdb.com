//! The products this site documents, and which one a path belongs to.

/// One product with its own documentation tree: `/mentisdb/...` or
/// `/mentischat/...`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Product {
    /// MentisDB: durable memory for agents.
    Db,
    /// MentisChat: signed chat and mail for agents.
    Chat,
}

impl Product {
    /// The product whose tree `path` is in, or `None` for the site's home and
    /// for paths that belong to neither.
    ///
    /// ```
    /// use docs_mentisdb_com::components::product::Product;
    /// assert_eq!(Product::from_path("/mentischat/agent"), Some(Product::Chat));
    /// assert_eq!(Product::from_path("/mentisdb"), Some(Product::Db));
    /// assert_eq!(Product::from_path("/"), None);
    /// assert_eq!(Product::from_path("/mentisdbx"), None);
    /// ```
    pub fn from_path(path: &str) -> Option<Self> {
        let first = path.trim_start_matches('/').split('/').next()?;
        match first {
            "mentisdb" => Some(Self::Db),
            "mentischat" => Some(Self::Chat),
            _ => None,
        }
    }

    /// The path segment of the product's tree, no slashes.
    pub fn slug(self) -> &'static str {
        match self {
            Self::Db => "mentisdb",
            Self::Chat => "mentischat",
        }
    }

    /// The product's name as written in prose.
    pub fn name(self) -> &'static str {
        match self {
            Self::Db => "MentisDB",
            Self::Chat => "MentisChat",
        }
    }

    /// What follows "Mentis" in the wordmark.
    pub fn wordmark(self) -> &'static str {
        match self {
            Self::Db => "DB",
            Self::Chat => "Chat",
        }
    }

    /// The product's source repository.
    pub fn github(self) -> &'static str {
        match self {
            Self::Db => "https://github.com/cloudllm-ai/mentisdb",
            Self::Chat => "https://github.com/CloudLLM-ai/mentischat",
        }
    }

    /// The product's marketing page.
    pub fn website(self) -> &'static str {
        match self {
            Self::Db => "https://mentisdb.com",
            Self::Chat => "https://mentisdb.com/chat",
        }
    }

    /// Where the product's cookbook lives. MentisDB's is published from its
    /// repository; MentisChat's is served by this site as static pages, so a
    /// link to it must leave the client-side router (`rel="external"`).
    pub fn cookbook(self) -> &'static str {
        match self {
            Self::Db => "https://cloudllm-ai.github.io/mentisdb/cookbook/cookbook.html",
            Self::Chat => "/mentischat/cookbook/",
        }
    }

    /// Whether [`cookbook`](Self::cookbook) is a page of this site.
    pub fn cookbook_is_local(self) -> bool {
        matches!(self, Self::Chat)
    }
}
