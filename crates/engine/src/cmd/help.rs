//! Help → the Waraq apps website and this app's GitHub repository. The commands return the URL;
//! the frontend opens it.

use serde_json::{Value, json};

use super::{CommandSpec, Result, always, cmd};

pub const WEBSITE_URL: &str = "https://waraqapps.com";

/// This app's source repository.
pub fn github_url() -> String {
    "https://github.com/waraq-apps/vectorwaraq".to_string()
}

pub fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(query "help.website", "More Waraq Apps", ["Help"], None, "{} → {url}", always, |_, _| url(WEBSITE_URL.into())),
        cmd!(query "help.github", "VectorWaraq on GitHub", ["Help"], None, "{} → {url} source code, issues and releases", always, |_, _| url(github_url())),
        cmd!(query "help.links", "Links", [], None, "{} → {website, github}", always, |_, _| {
            Ok(json!({ "website": WEBSITE_URL, "github": github_url() }))
        }),
    ]
}

fn url(u: String) -> Result<Value> {
    Ok(json!({ "url": u }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Session;

    #[test]
    fn links() {
        let mut s = Session::new();
        assert_eq!(s.execute("help.github", &json!({})).unwrap()["url"], "https://github.com/waraq-apps/vectorwaraq");
        assert_eq!(s.execute("help.links", &json!({})).unwrap()["website"], "https://waraqapps.com");
    }
}
