use crate::adapters::{AdapterEvent, ContextAdapter};
use crate::model::AdapterCapabilities;
use anyhow::Result;
use tokio::sync::mpsc;

#[derive(Debug, Default)]
pub struct KdeAdapter {
    running: bool,
}

impl KdeAdapter {
    pub fn new() -> Self {
        Self { running: false }
    }
}

pub fn probe_capabilities() -> Result<AdapterCapabilities> {
    Ok(crate::adapters::default_linux_capabilities("kde-plasma"))
}

impl ContextAdapter for KdeAdapter {
    fn name(&self) -> &'static str {
        "kde-plasma"
    }

    fn capabilities(&self) -> AdapterCapabilities {
        probe_capabilities().unwrap_or_default()
    }

    fn start(&mut self, _tx: mpsc::UnboundedSender<AdapterEvent>) -> Result<()> {
        self.running = true;
        // Capture loop implemented in Task 7.
        Ok(())
    }

    fn stop(&mut self) -> Result<()> {
        self.running = false;
        Ok(())
    }
}
