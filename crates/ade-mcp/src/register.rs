use std::path::Path;

use serde_json::json;

use crate::catalog;

pub const PROXY_FLAG: &str = "--mcp";
pub const HOME_FLAG: &str = "--home";
pub const SESSION_FLAG: &str = "--session";

pub fn registration(program: &Path, home: &Path, session: &str) -> String {
    json!({
        "mcpServers": {
            catalog::SERVER: {
                "command": program.to_string_lossy(),
                "args": [PROXY_FLAG, HOME_FLAG, home.to_string_lossy(), SESSION_FLAG, session],
            }
        }
    })
    .to_string()
}
