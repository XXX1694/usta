use anyhow::{Context as _, Result};

use crate::launch::Proxying;

pub fn serve(proxying: &Proxying) -> Result<()> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .enable_time()
        .build()
        .context("starting the tool server")?;
    let forward = ade_mcp::OverBridge::new(&proxying.home, &proxying.session);
    runtime
        .block_on(ade_mcp::serve_stdio(forward))
        .context("serving the device tools")
}
