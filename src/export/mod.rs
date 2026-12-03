// Copyright (c) 2026, Nathaniel T. Berry
// Licensed under the Apache License, Version 2.0.

//! Declarative exports for Amazon Bedrock AgentCore and Microsoft Foundry.
//!
//! These files are reviewable artifacts. They do not deploy, and they do not
//! invent a model id, account, execution role ARN, or tool connection.

mod bedrock;
mod bundle;
mod foundry;
mod run;

pub use run::{
    ExportRequest,
    run,
};

use crate::catalog::Resolve;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Target {
    Bedrock,
    Foundry,
}

impl Target {
    fn dir(self) -> &'static str {
        match self {
            Target::Bedrock => "bedrock",
            Target::Foundry => "foundry",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Role,
    Pack,
}

struct Item {
    kind: Kind,
    harness: String,
    /// Role id, or pack id.
    name: String,
    resolved: Resolve,
}

struct Bundle {
    prompt: String,
    skills: Vec<String>,
    rules: Vec<String>,
    agents: Vec<String>,
}

/// Role id used in a cloud name. A leading `{harness}-` is removed once so
/// `performance-coach` becomes `coach` and the harness is not repeated.
fn cloud_role<'a>(harness: &str, role: &'a str) -> &'a str {
    let prefix = format!("{harness}-");
    match role.strip_prefix(prefix.as_str()) {
        Some(rest) if !rest.is_empty() => rest,
        _ => role,
    }
}

fn sanitize(raw: &str, sep: char) -> String {
    let mut out = String::new();
    for c in raw.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c);
        } else if !out.ends_with(sep) {
            out.push(sep);
        }
    }
    let out = out.trim_matches(sep).to_string();
    if out.is_empty() {
        return "symkit".into();
    }
    if !out.starts_with(|c: char| c.is_ascii_alphabetic()) {
        format!("h{sep}{out}")
    } else {
        out
    }
}

fn with_header(header: &str, yaml: &str) -> String {
    let mut out = header.to_string();
    if !out.ends_with('\n') {
        out.push('\n');
    }
    out.push_str(yaml);
    ensure_trailing_nl(&out)
}

fn ensure_trailing_nl(text: &str) -> String {
    let mut out = text.to_string();
    if !out.ends_with('\n') {
        out.push('\n');
    }
    out
}
