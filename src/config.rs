use std::path::Path;

use serde::Deserialize;

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct Config {
    pub tools: ToolsConfig,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub struct ToolsConfig {
    pub codegraph: Option<String>,
    pub gitnexus: Option<String>,
    pub graphify: Option<String>,
}

impl Config {
    /// Find the nearest `.astack.toml` or `astack.toml`, walking up from `start`.
    pub fn load(start: &Path) -> Self {
        for dir in start.ancestors() {
            for name in [".astack.toml", "astack.toml"] {
                let path = dir.join(name);
                if !path.is_file() {
                    continue;
                }
                let Ok(text) = std::fs::read_to_string(&path) else {
                    continue;
                };
                match toml::from_str(&text) {
                    Ok(config) => return config,
                    Err(err) => eprintln!("astack: ignoring {}: {err}", path.display()),
                }
            }
        }
        Self::default()
    }

    pub fn tool_override(&self, binary: &str) -> Option<&str> {
        match binary {
            "codegraph" => self.tools.codegraph.as_deref(),
            "gitnexus" => self.tools.gitnexus.as_deref(),
            "graphify" => self.tools.graphify.as_deref(),
            _ => None,
        }
    }
}
