//! IronCode-style AI agent runtime bridge (native Rust port skeleton)
//!
//! This crate provides an in-process agent runtime inspired by IronCode. It exposes a small
//! orchestrator API that Warp's StartAgentExecutor will call.

use anyhow::Result;
use futures::channel::mpsc::{unbounded, UnboundedSender};
use serde::{Deserialize, Serialize};

pub mod orchestrator;

pub use orchestrator::{AgentEvent, AgentHandle, AgentOrchestrator, StartAgentOptions};
