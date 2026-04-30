use crate::*;
use anyhow::Result;
use futures::channel::mpsc::{UnboundedReceiver, UnboundedSender};
use futures::StreamExt;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tokio::task::JoinHandle;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StartAgentOptions {
    pub name: String,
    pub prompt: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AgentEvent {
    Started { agent_id: String },
    Error { message: String },
    Output { content: String },
}

#[derive(Clone)]
pub struct AgentHandle {
    tx: UnboundedSender<AgentEvent>,
}

impl AgentHandle {
    pub fn send_event(&self, ev: AgentEvent) {
        let _ = self.tx.unbounded_send(ev);
    }
}

pub struct AgentOrchestrator {
    agents: Arc<Mutex<HashMap<String, JoinHandle<()>>>>,
}

impl AgentOrchestrator {
    pub fn new() -> Self {
        AgentOrchestrator {
            agents: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn start_agent(
        &self,
        opts: StartAgentOptions,
    ) -> Result<(String, UnboundedReceiver<AgentEvent>)> {
        // Minimal implementation: spawn a background task that emits a Started event and an Output
        let agent_id = format!("ic-{}", uuid::Uuid::new_v4().to_string());
        let (tx, rx) = unbounded();
        let mut rx_clone = rx.clone();

        // Send Started event immediately
        let _ = tx.unbounded_send(AgentEvent::Started {
            agent_id: agent_id.clone(),
        });

        let prompt = opts.prompt.clone();
        let handle = tokio::spawn(async move {
            // Simulate agent output streaming
            let lines = vec![
                format!("Agent '{}' initialized", opts.name),
                format!("Prompt: {}", prompt),
            ];
            for l in lines {
                tokio::time::sleep(std::time::Duration::from_millis(200)).await;
                let _ = tx.unbounded_send(AgentEvent::Output { content: l });
            }
        });

        self.agents.lock().unwrap().insert(agent_id.clone(), handle);
        Ok((agent_id, rx_clone))
    }

    pub fn stop_agent(&self, agent_id: &str) -> Result<()> {
        if let Some(handle) = self.agents.lock().unwrap().remove(agent_id) {
            handle.abort();
        }
        Ok(())
    }
}
