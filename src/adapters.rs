// Copyright (c) 2026, Nathaniel T. Berry
// Licensed under the Apache License, Version 2.0.

use std::{
    fs,
    path::Path,
};

use serde::Deserialize;

use crate::{
    error::{
        Error,
        Result,
    },
    fsutil::{
        dir_nonempty,
        merge_tree,
        mirror_tree,
    },
};

/// Vendor names accepted by `--adapters` / `--adapter`. Order is the `all` set.
pub const ADAPTER_NAMES: &[&str] = &["grok", "claude", "codex", "kiro"];

pub fn all_adapters() -> Vec<String> {
    ADAPTER_NAMES.iter().map(|name| (*name).to_string()).collect()
}

fn known_adapter(name: &str) -> bool {
    ADAPTER_NAMES.contains(&name)
}

/// Relative path of one managed name under a vendor root (`.agents`, `.grok`, `.kiro`, …).
///
/// Kiro rules are steering files. Kiro has no `.kiro/rules/` directory.
pub fn managed_rel(kind: &str, vendor: &str, name: &str) -> Option<String> {
    if name.is_empty() {
        return None;
    }
    if vendor == ".kiro" && kind == "rules" {
        return Some(format!(".kiro/steering/symkit/{name}.md"));
    }
    if vendor == ".codex" && kind == "agents" {
        return Some(format!(".codex/agents/{name}.toml"));
    }
    match kind {
        "skills" => Some(format!("{vendor}/skills/{name}")),
        "agents" => Some(format!("{vendor}/agents/{name}.md")),
        "rules" => Some(format!("{vendor}/rules/{name}.md")),
        _ => None,
    }
}

/// Vendor roots prune and uninstall always check, including trees from an earlier adapter set.
pub fn prune_vendors(kind: &str) -> &'static [&'static str] {
    match kind {
        "skills" => &[".agents", ".grok", ".claude", ".codex", ".kiro"],
        "agents" => &[".agents", ".grok", ".claude", ".codex", ".kiro"],
        "rules" => &[".agents", ".grok", ".claude", ".kiro"],
        _ => &[],
    }
}

pub fn parse_adapters_spec(spec: &str) -> Result<Vec<String>> {
    let mut out = Vec::new();
    for tok in spec.split(|c: char| c == ',' || c.is_whitespace()) {
        if tok.is_empty() {
            continue;
        }
        match tok {
            "all" => return Ok(all_adapters()),
            "none" => return Ok(Vec::new()),
            name if known_adapter(name) => {
                if !out.iter().any(|a| a == name) {
                    out.push(name.to_string());
                }
            }
            other => return Err(Error::UnknownAdapter(other.to_string())),
        }
    }
    Ok(out)
}

pub fn add_adapter(list: &mut Vec<String>, name: &str) -> Result<()> {
    match name {
        "all" => {
            *list = all_adapters();
        }
        "none" => list.clear(),
        name if known_adapter(name) => {
            if !list.iter().any(|a| a == name) {
                list.push(name.to_string());
            }
        }
        other => return Err(Error::UnknownAdapter(other.to_string())),
    }
    Ok(())
}

pub fn resolve_adapters(
    spec: Option<&str>,
    extra: &[String],
    adapters_all: bool,
    default: &[String],
) -> Result<Vec<String>> {
    if adapters_all {
        return Ok(all_adapters());
    }
    let mut explicit = false;
    let mut out = Vec::new();
    if let Some(s) = spec {
        explicit = true;
        out = parse_adapters_spec(s)?;
    }
    for name in extra {
        if !explicit {
            out.clear();
            explicit = true;
        }
        add_adapter(&mut out, name)?;
    }
    if !explicit {
        out = default.to_vec();
    }
    Ok(out)
}

pub fn write_selected_adapters(target: &Path, adapters: &[String], root: bool) -> Result<()> {
    let label = if adapters.is_empty() {
        "none".to_string()
    } else {
        adapters.join(" ")
    };
    println!("Writing adapters ({label})...");
    if adapters.is_empty() {
        println!("  (canonical .agents/ only; no vendor mirrors)");
        return Ok(());
    }
    if adapters.iter().any(|a| a == "grok") {
        copy_vendor_tree(target, ".grok", root)?;
    }
    if adapters.iter().any(|a| a == "claude") {
        if !root {
            write_claude_pointer(target)?;
        }
        copy_vendor_tree(target, ".claude", root)?;
    }
    if adapters.iter().any(|a| a == "codex") {
        copy_codex_skills(target, root)?;
        copy_codex_agents(target)?;
    }
    if adapters.iter().any(|a| a == "kiro") {
        copy_kiro(target, root)?;
    }
    Ok(())
}

const POINTER_BEGIN: &str = "<!-- BEGIN symkit harness (do not edit this block) -->";
const POINTER_END: &str = "<!-- END symkit harness -->";

/// Point a user-level instructions file at the harness overlay.
///
/// Appends once. An existing file is left in place ahead of the block.
pub fn write_root_instruction_pointers(target: &Path, adapters: &[String], overlay_name: &str) -> Result<()> {
    if adapters.iter().any(|a| a == "claude") {
        let dir = target.join(".claude");
        if dir.join(overlay_name).is_file() {
            ensure_import_pointer(&dir.join("CLAUDE.md"), overlay_name)?;
            println!("  .claude/CLAUDE.md → {overlay_name}");
        }
    }
    if adapters.iter().any(|a| a == "codex") {
        let dir = target.join(".codex");
        let override_path = dir.join("AGENTS.override.md");
        if override_path.is_file() {
            eprintln!(
                "warn: {} exists; Codex reads it instead of AGENTS.md.",
                override_path.display()
            );
        }
        if dir.join(overlay_name).is_file() {
            ensure_import_pointer(&dir.join("AGENTS.md"), overlay_name)?;
            println!("  .codex/AGENTS.md → {overlay_name}");
        }
    }
    Ok(())
}

fn ensure_import_pointer(path: &Path, overlay: &str) -> Result<()> {
    let block = format!("{POINTER_BEGIN}\n@{overlay}\n{POINTER_END}\n");
    if path.is_file() {
        let existing = fs::read_to_string(path)?;
        if existing.contains(POINTER_BEGIN) {
            return Ok(());
        }
        let mut out = existing;
        if !out.is_empty() && !out.ends_with('\n') {
            out.push('\n');
        }
        if !out.is_empty() {
            out.push('\n');
        }
        out.push_str(&block);
        fs::write(path, out)?;
    } else {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, block)?;
    }
    Ok(())
}

fn write_claude_pointer(target: &Path) -> Result<()> {
    let overlay = target.join("AGENTS-SYMKIT.md").is_file();
    let agents = target.join("AGENTS.md").is_file();
    if !overlay && !agents {
        return Ok(());
    }
    let mut body = String::new();
    if overlay {
        body.push_str("@AGENTS-SYMKIT.md\n");
    }
    if agents {
        body.push_str("@AGENTS.md\n");
    }
    body.push_str(
        "\n<!-- Adapter for Claude Code. Harness rules in AGENTS-SYMKIT.md; repo rules in AGENTS.md (symkit). -->\n",
    );
    fs::write(target.join("CLAUDE.md"), body)?;
    println!("  adapter CLAUDE.md → harness/repo AGENTS files");
    Ok(())
}

fn copy_vendor_tree(target: &Path, vendor_root: &str, root: bool) -> Result<()> {
    for kind in ["rules", "skills", "agents"] {
        let src = target.join(".agents").join(kind);
        if dir_nonempty(&src) {
            let dest = target.join(vendor_root).join(kind);
            if root {
                // Keep skills and agents the user already had. Project installs
                // replace the vendor tree so it stays a mirror of .agents/.
                merge_tree(&src, &dest)?;
            } else {
                mirror_tree(&src, &dest)?;
            }
            println!("  adapter {vendor_root}/{kind}/ ← .agents/{kind}/");
        }
    }
    Ok(())
}

fn copy_codex_skills(target: &Path, root: bool) -> Result<()> {
    let src = target.join(".agents").join("skills");
    if dir_nonempty(&src) {
        let dest = target.join(".codex").join("skills");
        if root {
            merge_tree(&src, &dest)?;
        } else {
            mirror_tree(&src, &dest)?;
        }
        println!("  adapter .codex/skills/ ← .agents/skills/");
    }
    Ok(())
}

#[derive(Debug, Default, Deserialize)]
struct AgentFrontmatter {
    #[serde(default)]
    name: String,
    #[serde(default)]
    description: String,
}

/// Codex custom agents are one TOML file per agent. The canonical symkit
/// agent stays markdown so Grok, Claude, and Kiro can share it.
fn copy_codex_agents(target: &Path) -> Result<()> {
    let src = target.join(".agents").join("agents");
    if !dir_nonempty(&src) {
        return Ok(());
    }
    let dest = target.join(".codex").join("agents");
    fs::create_dir_all(&dest)?;
    let mut wrote = false;
    for entry in fs::read_dir(&src)? {
        let entry = entry?;
        if !entry.file_type()?.is_file() {
            continue;
        }
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("md") {
            continue;
        }
        let fallback = path
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .unwrap_or_default();
        let text = fs::read_to_string(&path)?;
        match codex_agent_toml(&fallback, &text) {
            Ok(agent) => {
                let out = dest.join(format!("{fallback}.toml"));
                fs::write(&out, agent)?;
                wrote = true;
            }
            Err(err) => {
                eprintln!("warn: skip Codex agent {fallback}: {err}");
            }
        }
    }
    if wrote {
        println!("  adapter .codex/agents/ ← .agents/agents/");
    }
    Ok(())
}

fn codex_agent_toml(fallback_name: &str, source: &str) -> Result<String> {
    let (front, body) = split_frontmatter(source)
        .ok_or_else(|| Error::Msg(format!("agent '{fallback_name}' has no YAML frontmatter for Codex")))?;
    let parsed: AgentFrontmatter = serde_yaml::from_str(front)?;
    let name = if parsed.name.trim().is_empty() {
        fallback_name
    } else {
        parsed.name.trim()
    };
    let description = parsed.description.trim();
    let instructions = strip_leading_copyright(body).trim();
    if name.is_empty() {
        return Err(Error::Msg("Codex agent name is empty".into()));
    }
    if description.is_empty() {
        return Err(Error::Msg(format!("agent '{name}' has no description for Codex")));
    }
    if instructions.is_empty() {
        return Err(Error::Msg(format!("agent '{name}' has no body for Codex")));
    }
    Ok(format!(
        "name = {}\ndescription = {}\ndeveloper_instructions = {}\n",
        toml_string(name),
        toml_string(description),
        toml_multiline(instructions)
    ))
}

fn split_frontmatter(source: &str) -> Option<(&str, &str)> {
    let rest = source.strip_prefix("---\n")?;
    let end = rest.find("\n---\n")?;
    Some((&rest[..end], &rest[end + 5..]))
}

fn strip_leading_copyright(body: &str) -> &str {
    let trimmed = body.trim_start();
    let Some(rest) = trimmed.strip_prefix("<!--") else {
        return body;
    };
    let Some(end) = rest.find("-->") else {
        return body;
    };
    if rest[..end].contains("Copyright") {
        rest[end + 3..].trim_start()
    } else {
        body
    }
}

/// Multi-line basic strings keep generated agents readable. Only triple
/// quotes and trailing backslashes need special handling beyond escapes.
fn toml_multiline(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 8);
    out.push_str("\"\"\"\n");
    let mut quote_run = 0;
    for ch in value.chars() {
        match ch {
            '"' => {
                quote_run += 1;
                if quote_run == 3 {
                    out.push_str("\\\"\"\"");
                    quote_run = 0;
                } else {
                    out.push('"');
                }
            }
            '\\' => {
                out.push_str("\\\\");
                quote_run = 0;
            }
            '\n' => {
                out.push('\n');
                quote_run = 0;
            }
            '\r' => {
                out.push_str("\\r");
                quote_run = 0;
            }
            '\t' => {
                out.push('\t');
                quote_run = 0;
            }
            c if c <= '\u{1f}' || c == '\u{7f}' => {
                out.push_str(&format!("\\u{:04X}", c as u32));
                quote_run = 0;
            }
            c => {
                out.push(c);
                quote_run = 0;
            }
        }
    }
    out.push_str("\n\"\"\"");
    out
}

/// TOML basic strings use JSON-style escapes. The source is valid UTF-8, so
/// only quotes, backslashes, and control characters need escaping.
fn toml_string(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0c}' => out.push_str("\\f"),
            c if c <= '\u{1f}' || c == '\u{7f}' => {
                out.push_str(&format!("\\u{:04X}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Kiro reads rules as steering and agents as custom agents.
///
/// `.kiro/skills/`, `.kiro/agents/`, and `.kiro/steering/` also hold files the
/// user wrote (foundation steering, their own skills, specs next door). Copy
/// managed names only. On a project install, `.kiro/steering/symkit/` is the
/// symkit-owned slice and is replaced so a dropped rule does not linger.
fn copy_kiro(target: &Path, root: bool) -> Result<()> {
    copy_kiro_skills(target)?;
    copy_kiro_rules(target, root)?;
    if !root {
        copy_kiro_project_overlay(target)?;
    }
    copy_kiro_agents(target, root)?;
    Ok(())
}

fn copy_kiro_skills(target: &Path) -> Result<()> {
    let src = target.join(".agents").join("skills");
    if !dir_nonempty(&src) {
        return Ok(());
    }
    let dest = target.join(".kiro").join("skills");
    fs::create_dir_all(&dest)?;
    for entry in fs::read_dir(&src)? {
        let entry = entry?;
        if !entry.file_type()?.is_dir() {
            continue;
        }
        replace_path(&entry.path(), &dest.join(entry.file_name()))?;
    }
    println!("  adapter .kiro/skills/ ← .agents/skills/");
    Ok(())
}

fn copy_kiro_rules(target: &Path, root: bool) -> Result<()> {
    let src = target.join(".agents").join("rules");
    if !dir_nonempty(&src) {
        return Ok(());
    }
    let dest = target.join(".kiro").join("steering").join("symkit");
    if root {
        merge_tree(&src, &dest)?;
    } else {
        mirror_tree(&src, &dest)?;
    }
    println!("  adapter .kiro/steering/symkit/ ← .agents/rules/");
    Ok(())
}

fn copy_kiro_project_overlay(target: &Path) -> Result<()> {
    let src = target.join("AGENTS-SYMKIT.md");
    if !src.is_file() {
        return Ok(());
    }
    let dest = target
        .join(".kiro")
        .join("steering")
        .join("symkit")
        .join("AGENTS-SYMKIT.md");
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::copy(&src, &dest)?;
    println!("  adapter .kiro/steering/symkit/AGENTS-SYMKIT.md ← AGENTS-SYMKIT.md");
    Ok(())
}

fn copy_kiro_agents(target: &Path, root: bool) -> Result<()> {
    let src = target.join(".agents").join("agents");
    if !dir_nonempty(&src) {
        return Ok(());
    }
    let dest = target.join(".kiro").join("agents");
    fs::create_dir_all(&dest)?;
    let mut wrote = false;
    for entry in fs::read_dir(&src)? {
        let entry = entry?;
        if !entry.file_type()?.is_file() {
            continue;
        }
        let name = entry.file_name();
        if !name.to_string_lossy().ends_with(".md") {
            continue;
        }
        let text = fs::read_to_string(entry.path())?;
        fs::write(dest.join(&name), inject_kiro_resources(&text, root))?;
        wrote = true;
    }
    if wrote {
        println!("  adapter .kiro/agents/ ← .agents/agents/");
    }
    Ok(())
}

fn replace_path(src: &Path, dest: &Path) -> Result<()> {
    if dest.exists() {
        if dest.is_dir() {
            fs::remove_dir_all(dest)?;
        } else {
            fs::remove_file(dest)?;
        }
    }
    if src.is_dir() {
        merge_tree(src, dest)?;
    } else if src.is_file() {
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::copy(src, dest)?;
    }
    Ok(())
}

/// Custom agents do not load steering or skills unless `resources` lists them.
/// `tools` stays unset so Kiro keeps its built-in set.
///
/// A home agent resolves `~/` to `KIRO_HOME`'s default (`~/.kiro`). Workspace
/// paths still pick up a project `.kiro/` when that agent runs inside a repo.
fn inject_kiro_resources(source: &str, root: bool) -> String {
    let block = kiro_resource_block(root);
    let Some(after_open) = source.strip_prefix("---\n") else {
        return format!("---\n{block}---\n\n{source}");
    };
    if let Some(idx) = after_open.find("\n---") {
        let front = &after_open[..idx];
        if front
            .lines()
            .any(|line| line.split(':').next().unwrap_or("").trim() == "resources")
        {
            return source.to_string();
        }
        let close_and_body = &after_open[idx + 1..];
        return format!("---\n{front}\n{block}{close_and_body}");
    }
    format!("---\n{block}---\n\n{source}")
}

fn kiro_resource_block(root: bool) -> &'static str {
    if root {
        "\
resources:
  - file://~/.kiro/steering/**/*.md
  - file://.kiro/steering/**/*.md
  - skill://~/.kiro/skills/**/SKILL.md
  - skill://.kiro/skills/**/SKILL.md
"
    } else {
        "\
resources:
  - file://.kiro/steering/**/*.md
  - skill://.kiro/skills/**/SKILL.md
"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn root_pointer_appends_once() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("CLAUDE.md");
        fs::write(&path, "keep me\n").unwrap();
        ensure_import_pointer(&path, "AGENTS-SYMKIT.md").unwrap();
        ensure_import_pointer(&path, "AGENTS-SYMKIT.md").unwrap();
        let text = fs::read_to_string(&path).unwrap();
        assert!(text.starts_with("keep me"));
        assert_eq!(text.matches(POINTER_BEGIN).count(), 1);
        assert!(text.contains("@AGENTS-SYMKIT.md"));
    }

    #[test]
    fn spec_all_none() {
        assert_eq!(parse_adapters_spec("all").unwrap(), ["grok", "claude", "codex", "kiro"]);
        assert!(parse_adapters_spec("none").unwrap().is_empty());
        assert_eq!(parse_adapters_spec("grok,claude").unwrap(), ["grok", "claude"]);
        assert_eq!(parse_adapters_spec("grok,kiro").unwrap(), ["grok", "kiro"]);
    }

    #[test]
    fn codex_agent_toml_uses_frontmatter_and_body() {
        let src = "---\nname: reviewer\ndescription: >\n  Reads a draft.\n  Does not rewrite.\n---\n\n<!--\nCopyright.\n-->\n\n# Reviewer\n\nReturn notes.\n";
        let out = codex_agent_toml("fallback", src).unwrap();
        assert!(out.contains("name = \"reviewer\"\n"));
        assert!(out.contains("description = \"Reads a draft. Does not rewrite.\"\n"));
        assert!(out.contains("developer_instructions = \"\"\"\n# Reviewer\n\nReturn notes.\n\"\"\"\n"));
        assert!(!out.contains("Copyright"));
        assert!(!out.contains("fallback"));
    }

    #[test]
    fn codex_agent_toml_escapes_strings() {
        let src = "---\nname: quote\ndescription: Say \"hi\".\n---\n\n# Quote\n\nUse \"\"\" and \\\\ well.\n";
        let out = codex_agent_toml("quote", src).unwrap();
        assert!(out.contains("description = \"Say \\\"hi\\\".\"\n"));
        assert!(out.contains("\\\"\"\""));
        assert!(out.contains("\\\\"));
    }

    #[test]
    fn codex_agent_toml_rejects_missing_frontmatter() {
        let err = codex_agent_toml("engineer", "# Engineer\n").unwrap_err();
        assert!(err.to_string().contains("frontmatter"));
    }

    #[test]
    fn codex_agent_paths_are_toml() {
        assert_eq!(
            managed_rel("agents", ".codex", "engineer").as_deref(),
            Some(".codex/agents/engineer.toml")
        );
        assert!(prune_vendors("agents").contains(&".codex"));
    }

    #[test]
    fn codex_project_copy_keeps_user_toml() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir_all(root.join(".agents/agents")).unwrap();
        fs::write(
            root.join(".agents/agents/engineer.md"),
            "---\nname: engineer\ndescription: Builds.\n---\n\n# Engineer\n\nBuild.\n",
        )
        .unwrap();
        fs::create_dir_all(root.join(".codex/agents")).unwrap();
        fs::write(root.join(".codex/agents/mine.toml"), "mine\n").unwrap();

        write_selected_adapters(root, &["codex".into()], false).unwrap();

        assert_eq!(
            fs::read_to_string(root.join(".codex/agents/mine.toml")).unwrap(),
            "mine\n"
        );
        let agent = fs::read_to_string(root.join(".codex/agents/engineer.toml")).unwrap();
        assert!(agent.contains("name = \"engineer\""));
        assert!(agent.contains("developer_instructions = \"\"\""));
    }

    #[test]
    fn kiro_resources_land_before_closing_frontmatter() {
        let src = "---\nname: engineer\ndescription: >\n  Hello.\n---\n\n# Engineer\n";
        let out = inject_kiro_resources(src, false);
        assert!(out.contains("name: engineer\n"));
        assert!(out.contains("skill://.kiro/skills/**/SKILL.md\n---\n"));
        assert!(out.contains("# Engineer\n"));
        assert!(!out.contains("tools:"));
        let again = inject_kiro_resources(&out, false);
        assert_eq!(again.matches("resources:").count(), 1);
    }

    #[test]
    fn kiro_project_copy_keeps_user_files() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir_all(root.join(".agents/rules")).unwrap();
        fs::write(root.join(".agents/rules/secrets.md"), "# Secrets\n").unwrap();
        fs::create_dir_all(root.join(".agents/skills/write-tests")).unwrap();
        fs::write(root.join(".agents/skills/write-tests/SKILL.md"), "kit\n").unwrap();
        fs::create_dir_all(root.join(".agents/agents")).unwrap();
        fs::write(
            root.join(".agents/agents/engineer.md"),
            "---\nname: engineer\n---\n\n# Engineer\n",
        )
        .unwrap();
        fs::write(root.join("AGENTS-SYMKIT.md"), "# overlay\n").unwrap();
        fs::create_dir_all(root.join(".kiro/steering")).unwrap();
        fs::write(root.join(".kiro/steering/product.md"), "# Product\n").unwrap();
        fs::create_dir_all(root.join(".kiro/specs")).unwrap();
        fs::write(root.join(".kiro/specs/idea.md"), "spec\n").unwrap();
        fs::create_dir_all(root.join(".kiro/skills/local-skill")).unwrap();
        fs::write(root.join(".kiro/skills/local-skill/SKILL.md"), "local\n").unwrap();
        fs::create_dir_all(root.join(".kiro/agents")).unwrap();
        fs::write(root.join(".kiro/agents/mine.md"), "mine\n").unwrap();
        fs::create_dir_all(root.join(".kiro/steering/symkit")).unwrap();
        fs::write(root.join(".kiro/steering/symkit/old-rule.md"), "old\n").unwrap();

        write_selected_adapters(root, &["kiro".into()], false).unwrap();

        assert_eq!(
            fs::read_to_string(root.join(".kiro/steering/product.md")).unwrap(),
            "# Product\n"
        );
        assert!(root.join(".kiro/specs/idea.md").is_file());
        assert_eq!(
            fs::read_to_string(root.join(".kiro/skills/local-skill/SKILL.md")).unwrap(),
            "local\n"
        );
        assert!(root.join(".kiro/skills/write-tests/SKILL.md").is_file());
        assert_eq!(fs::read_to_string(root.join(".kiro/agents/mine.md")).unwrap(), "mine\n");
        let agent = fs::read_to_string(root.join(".kiro/agents/engineer.md")).unwrap();
        assert!(agent.contains("skill://.kiro/skills/**/SKILL.md"));
        assert!(!agent.contains("~/"));
        assert!(root.join(".kiro/steering/symkit/secrets.md").is_file());
        assert!(!root.join(".kiro/steering/symkit/old-rule.md").exists());
        assert_eq!(
            fs::read_to_string(root.join(".kiro/steering/symkit/AGENTS-SYMKIT.md")).unwrap(),
            "# overlay\n"
        );
    }

    #[test]
    fn kiro_root_merges_personal_skill() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::create_dir_all(root.join(".agents/skills/write-tests")).unwrap();
        fs::write(root.join(".agents/skills/write-tests/SKILL.md"), "kit\n").unwrap();
        fs::create_dir_all(root.join(".agents/agents")).unwrap();
        fs::write(root.join(".agents/agents/engineer.md"), "---\nname: engineer\n---\n").unwrap();
        fs::create_dir_all(root.join(".kiro/skills/qc-things")).unwrap();
        fs::write(root.join(".kiro/skills/qc-things/SKILL.md"), "personal\n").unwrap();
        fs::create_dir_all(root.join(".kiro/steering/symkit")).unwrap();
        fs::write(root.join(".kiro/steering/symkit/notes.md"), "keep\n").unwrap();

        write_selected_adapters(root, &["kiro".into()], true).unwrap();

        assert_eq!(
            fs::read_to_string(root.join(".kiro/skills/qc-things/SKILL.md")).unwrap(),
            "personal\n"
        );
        assert!(root.join(".kiro/skills/write-tests/SKILL.md").is_file());
        assert_eq!(
            fs::read_to_string(root.join(".kiro/steering/symkit/notes.md")).unwrap(),
            "keep\n"
        );
        let agent = fs::read_to_string(root.join(".kiro/agents/engineer.md")).unwrap();
        assert!(agent.contains("skill://~/.kiro/skills/**/SKILL.md"));
        assert!(!root.join(".kiro/steering/symkit/AGENTS-SYMKIT.md").exists());
    }
}
