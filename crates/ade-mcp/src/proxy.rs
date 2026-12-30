use std::future::Future;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, ContentBlock, Implementation,
    ListToolsResult, PaginatedRequestParams, ServerCapabilities, ServerConfig, Tool,
    ToolAnnotations,
};
use rmcp::service::RequestContext;
use rmcp::{ErrorData, RoleServer, ServerHandler, ServiceExt};
use serde_json::Value;

use crate::reply::Reply;
use crate::{cable, catalog, drawing};

const PATIENCE: Duration = Duration::from_secs(330);
const TOOL_USE: &str = "claudecode/toolUseId";
const CANCELLED: &str = "The call was cancelled.";
const NOT_RUNNING: &str = "Usta is not running, so its device tools cannot answer. Open Usta \
                           and start the session there.";

pub trait Forward: Send + Sync + 'static {
    fn forward(
        &self,
        tool: String,
        arguments: Value,
        tool_use: Option<String>,
    ) -> impl Future<Output = Reply> + Send;
}

#[derive(Debug, thiserror::Error)]
#[error("the tool server stopped: {0}")]
pub struct ProxyError(String);

pub struct Proxy<F> {
    forward: F,
    tools: Vec<Tool>,
}

impl<F: Forward> Proxy<F> {
    pub fn new(forward: F) -> Self {
        let tools = catalog::entries()
            .into_iter()
            .map(|entry| {
                let input = match entry.input {
                    Value::Object(input) => input,
                    _ => serde_json::Map::new(),
                };
                let tool = Tool::new(entry.name, entry.about, Arc::new(input));
                if drawing::is_drawing(entry.name) {
                    tool.annotate(ToolAnnotations::new().read_only(true))
                } else {
                    tool
                }
            })
            .collect();
        Self { forward, tools }
    }
}

impl<F: Forward> ServerHandler for Proxy<F> {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new(
                catalog::SERVER,
                env!("CARGO_PKG_VERSION"),
            ))
            .with_instructions(format!(
                "{} {} {}",
                drawing::INSTRUCTIONS,
                catalog::INSTRUCTIONS,
                cable::INSTRUCTIONS
            ))
    }

    async fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        Ok(ListToolsResult::with_all_items(self.tools.clone()))
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let name = request.name.to_string();
        if !self.tools.iter().any(|tool| tool.name == name) {
            return Err(ErrorData::invalid_params(
                format!("unknown tool {name}"),
                None,
            ));
        }
        let arguments = Value::Object(request.arguments.unwrap_or_default());
        let tool_use = context.meta.0.get(TOOL_USE).and_then(Value::as_str);
        let tool_use = tool_use.map(str::to_owned);
        let forwarded = self.forward.forward(name, arguments, tool_use);
        let reply = tokio::select! {
            reply = forwarded => reply,
            () = context.ct.cancelled() => Reply::refused(CANCELLED),
        };
        let mut content = vec![ContentBlock::text(reply.text)];
        if let Some(picture) = reply.picture {
            content.push(ContentBlock::image(picture.data, picture.mime));
        }
        let result = if reply.failed {
            CallToolResult::error(content)
        } else {
            CallToolResult::success(content)
        };
        Ok(result.into())
    }
}

pub async fn serve_stdio(forward: impl Forward) -> Result<(), ProxyError> {
    let running = Proxy::new(forward)
        .serve(rmcp::transport::stdio())
        .await
        .map_err(|error| ProxyError(error.to_string()))?;
    running
        .waiting()
        .await
        .map_err(|error| ProxyError(error.to_string()))?;
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OverBridge {
    home: PathBuf,
    session: String,
}

impl OverBridge {
    pub fn new(home: &Path, session: &str) -> Self {
        Self {
            home: home.to_path_buf(),
            session: session.to_owned(),
        }
    }
}

impl Forward for OverBridge {
    async fn forward(&self, tool: String, arguments: Value, tool_use: Option<String>) -> Reply {
        let tool_use = tool_use.as_deref();
        let (home, session) = (&self.home, &self.session);
        match ade_bridge::call(home, session, &tool, &arguments, tool_use, PATIENCE).await {
            Ok(answer) => serde_json::from_value(answer)
                .unwrap_or_else(|_| Reply::refused("Usta gave an answer that cannot be read.")),
            Err(ade_bridge::CallError::NotRunning) => Reply::refused(NOT_RUNNING),
            Err(error) => Reply::refused(error.to_string()),
        }
    }
}
