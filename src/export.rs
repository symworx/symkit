// Copyright (c) 2026, Nathaniel T. Berry
// Licensed under the Apache License, Version 2.0.

//! Declarative exports for Amazon Bedrock AgentCore and Microsoft Foundry.
//!
//! These files are reviewable artifacts. They do not deploy, and they do not
//! invent a model id, account, execution role ARN, or tool connection.

use std::{
    env,
    fs,
    io::{self, IsTerminal, Write},
    path::{Path, PathBuf},
};

use serde::Serialize;

use crate::{
    catalog::{Catalog, Resolve},
    error::{Error, Result},
    fsutil::merge_tree,
    kit::is_kit_root,
};

const BEDROCK_NAME_MAX: usize = 40;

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

pub struct ExportRequest {
    pub kit_root: PathBuf,
    pub dest: PathBuf,
    pub catalog: Catalog,
    pub targets: Vec<String>,
    pub harness: Option<String>,
    pub role: Option<String>,
    pub packs: Vec<String>,
    pub all: bool,
    pub yes: bool,
    pub dry_run: bool,
}

pub fn run(req: &ExportRequest) -> Result<()> {
    if path_inside_kit(&req.kit_root, &req.dest) || is_kit_root(&req.dest) {
        return Err(Error::Msg(
            "refusing to export into the symkit repo itself".into(),
        ));
    }
    let targets = parse_targets(&req.targets)?;
    let items = selections(req)?;
    preview(req, &targets, &items);
    confirm(req)?;
    if req.dry_run {
        return Ok(());
    }

    let mut index: Vec<(Target, &Item, PathBuf)> = Vec::new();
    for target in &targets {
        for item in &items {
            let rel = artifact_rel(*target, item);
            let dir = req.dest.join(&rel);
            write_item(&req.kit_root, &req.catalog, *target, item, &dir)?;
            println!("  {}", posix(&rel));
            index.push((*target, item, rel));
        }
    }
    write_index(&req.dest, &index)?;
    println!();
    println!("Done. Review the artifacts (not deployed, not committed).");
    println!("  {}", req.dest.display());
    Ok(())
}

fn preview(req: &ExportRequest, targets: &[Target], items: &[Item]) {
    println!("Export:  {}", req.dest.display());
    println!(
        "Targets: {}",
        targets
            .iter()
            .map(|target| target.dir())
            .collect::<Vec<_>>()
            .join(" ")
    );
    println!("Items:   {}", items.len());
    for item in items {
        let kind = match item.kind {
            Kind::Role => "role",
            Kind::Pack => "pack",
        };
        let private = if item.resolved.private.is_empty() {
            "(none)".to_string()
        } else {
            item.resolved.private.join(" ")
        };
        println!("  {kind} {}/{}  private: {private}", item.harness, item.name);
    }
    println!("Writes reviewable artifacts. Does not deploy or choose a model.");
    if items.iter().any(|item| !item.resolved.private.is_empty()) {
        println!(
            "Private packs are staff-local. Do not publish those artifacts to student-facing trees."
        );
    }
}

fn confirm(req: &ExportRequest) -> Result<()> {
    if req.dry_run {
        println!();
        println!("Dry run — no files written.");
        return Ok(());
    }
    if req.yes {
        return Ok(());
    }
    if !io::stdin().is_terminal() {
        return Err(Error::NeedYes);
    }
    print!("\nProceed? [y/N] ");
    io::stdout().flush()?;
    let mut ans = String::new();
    io::stdin().read_line(&mut ans)?;
    match ans.trim() {
        "y" | "Y" | "yes" | "YES" => Ok(()),
        _ => {
            println!("Aborted.");
            std::process::exit(1);
        }
    }
}

fn parse_targets(raw: &[String]) -> Result<Vec<Target>> {
    if raw.is_empty() {
        return Err(Error::Msg(
            "pass --to bedrock, --to foundry, or --to all".into(),
        ));
    }
    let mut out = Vec::new();
    for value in raw {
        for tok in value.split(|c: char| c == ',' || c.is_whitespace()) {
            if tok.is_empty() {
                continue;
            }
            let targets: &[Target] = match tok {
                "all" => &[Target::Bedrock, Target::Foundry],
                "bedrock" => &[Target::Bedrock],
                "foundry" => &[Target::Foundry],
                other => {
                    return Err(Error::Msg(format!(
                        "unknown export target '{other}' (bedrock|foundry|all)"
                    )));
                }
            };
            for target in targets {
                if !out.contains(target) {
                    out.push(*target);
                }
            }
        }
    }
    if out.is_empty() {
        return Err(Error::Msg(
            "pass --to bedrock, --to foundry, or --to all".into(),
        ));
    }
    Ok(out)
}

fn selections(req: &ExportRequest) -> Result<Vec<Item>> {
    if req.all {
        if req.harness.is_some() || req.role.is_some() || !req.packs.is_empty() {
            return Err(Error::Msg(
                "--all does not take --harness, --role, or --pack".into(),
            ));
        }
        let mut items = Vec::new();
        for (harness, spec) in &req.catalog.harnesses {
            if spec.status != "active" {
                continue;
            }
            for role in spec.roles.keys() {
                items.push(role_item(&req.catalog, harness, role)?);
            }
        }
        if items.is_empty() {
            return Err(Error::Msg(
                "catalog has no active harness roles to export".into(),
            ));
        }
        return Ok(items);
    }

    let Some(harness) = req.harness.as_deref() else {
        return Err(Error::Msg(
            "pass --harness, or --all for every active role".into(),
        ));
    };
    if !req.packs.is_empty() {
        if req.role.is_some() {
            return Err(Error::Msg("pass --role or --pack, not both".into()));
        }
        let mut items = Vec::new();
        for pack in &req.packs {
            if items.iter().any(|item: &Item| item.name == *pack) {
                continue;
            }
            let resolved = req.catalog.resolve(harness, None, &[pack.clone()])?;
            items.push(Item {
                kind: Kind::Pack,
                harness: resolved.harness.clone(),
                name: pack.clone(),
                resolved,
            });
        }
        return Ok(items);
    }
    if let Some(role) = req.role.as_deref() {
        return Ok(vec![role_item(&req.catalog, harness, role)?]);
    }
    let spec = req.catalog.harness(harness)?;
    if spec.roles.is_empty() {
        return Err(Error::Msg(format!("harness '{harness}' has no roles")));
    }
    let mut items = Vec::new();
    for role in spec.roles.keys() {
        items.push(role_item(&req.catalog, harness, role)?);
    }
    Ok(items)
}

fn role_item(catalog: &Catalog, harness: &str, role: &str) -> Result<Item> {
    let resolved = catalog.resolve(harness, Some(role), &[])?;
    Ok(Item {
        kind: Kind::Role,
        harness: resolved.harness.clone(),
        name: resolved.role.clone(),
        resolved,
    })
}

fn artifact_rel(target: Target, item: &Item) -> PathBuf {
    let slot = match item.kind {
        Kind::Role => PathBuf::from(&item.name),
        Kind::Pack => PathBuf::from("packs").join(&item.name),
    };
    PathBuf::from(target.dir())
        .join(&item.harness)
        .join(slot)
}

struct Bundle {
    prompt: String,
    skills: Vec<String>,
    rules: Vec<String>,
    agents: Vec<String>,
}

fn write_item(
    kit: &Path,
    catalog: &Catalog,
    target: Target,
    item: &Item,
    dir: &Path,
) -> Result<()> {
    let bundle = build_bundle(kit, catalog, item)?;
    if dir.exists() {
        fs::remove_dir_all(dir)?;
    }
    fs::create_dir_all(dir)?;
    for name in &bundle.skills {
        let src = kit.join(catalog.skill_path(name));
        if !src.is_dir() {
            return Err(Error::UnknownSkill {
                name: name.clone(),
                path: src,
            });
        }
        merge_tree(&src, &dir.join("skills").join(name))?;
    }
    match target {
        Target::Bedrock => write_bedrock(dir, item, &bundle)?,
        Target::Foundry => write_foundry(catalog, dir, item, &bundle)?,
    }
    fs::write(dir.join("EXPORT_NOTES.md"), notes(target, item, &bundle))?;
    Ok(())
}

fn build_bundle(kit: &Path, catalog: &Catalog, item: &Item) -> Result<Bundle> {
    let resolved = &item.resolved;
    let mut overlay = None;
    let mut rules: Vec<(String, String)> = Vec::new();
    let mut agents: Vec<(String, String)> = Vec::new();

    if !resolved.core_rules.is_empty() {
        merge_named_md(&kit.join(&resolved.core_rules), &mut rules)?;
    }
    for pkg in &resolved.packages {
        let root = kit.join(catalog.package_path(&item.harness, pkg)?);
        let agents_md = root.join("AGENTS.md");
        if agents_md.is_file() {
            overlay = Some(fs::read_to_string(agents_md)?);
        }
        merge_named_md(&root.join(".agents").join("rules"), &mut rules)?;
        merge_named_md(&root.join(".agents").join("agents"), &mut agents)?;
    }
    rules.retain(|(name, _)| !resolved.prune.rules.iter().any(|pruned| pruned == name));
    agents.retain(|(name, _)| !resolved.prune.agents.iter().any(|pruned| pruned == name));

    let mut skills = resolved.skills.clone();
    skills.retain(|name| !resolved.prune.skills.iter().any(|pruned| pruned == name));

    let mut prompt = String::new();
    let label = match item.kind {
        Kind::Role => format!("role {}", item.name),
        Kind::Pack => format!("pack {}", item.name),
    };
    prompt.push_str(&format!(
        "<!-- Generated by symkit from harness {}, {label}. -->\n\n",
        item.harness
    ));
    if let Some(body) = overlay {
        prompt.push_str(body.trim());
        prompt.push_str("\n\n");
    }
    if !rules.is_empty() {
        prompt.push_str("## Rules\n\n");
        for (name, body) in &rules {
            prompt.push_str(&format!("### {name}\n\n"));
            prompt.push_str(body.trim());
            prompt.push_str("\n\n");
        }
    }
    if !agents.is_empty() {
        prompt.push_str("## Agents\n\n");
        for (name, body) in &agents {
            prompt.push_str(&format!("### {name}\n\n"));
            prompt.push_str(body.trim());
            prompt.push_str("\n\n");
        }
    }
    Ok(Bundle {
        prompt,
        rules: rules.into_iter().map(|(name, _)| name).collect(),
        agents: agents.into_iter().map(|(name, _)| name).collect(),
        skills,
    })
}

fn merge_named_md(dir: &Path, out: &mut Vec<(String, String)>) -> Result<()> {
    if !dir.is_dir() {
        return Ok(());
    }
    let mut paths: Vec<PathBuf> = fs::read_dir(dir)?
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| path.is_file() && path.extension().is_some_and(|ext| ext == "md"))
        .collect();
    paths.sort();
    for path in paths {
        let Some(stem) = path.file_stem().and_then(|stem| stem.to_str()) else {
            continue;
        };
        let body = fs::read_to_string(&path)?;
        if let Some(slot) = out.iter_mut().find(|(name, _)| name == stem) {
            slot.1 = body;
        } else {
            out.push((stem.to_string(), body));
        }
    }
    Ok(())
}

#[derive(Serialize)]
struct BedrockFile<'a> {
    #[serde(rename = "harnessName")]
    harness_name: &'a str,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    skills: Vec<BedrockSkill>,
}

#[derive(Serialize)]
struct BedrockSkill {
    path: String,
}

fn write_bedrock(dir: &Path, item: &Item, bundle: &Bundle) -> Result<()> {
    let (harness_name, _) = bedrock_name(item);
    let file = BedrockFile {
        harness_name: &harness_name,
        skills: bundle
            .skills
            .iter()
            .map(|name| BedrockSkill {
                path: format!("skills/{name}"),
            })
            .collect(),
    };
    let yaml = serde_yaml::to_string(&file)?;
    let header = "\
# Generated by symkit. Review before any deploy.
# Amazon Bedrock AgentCore harness config (CreateHarness field names).
# Not a classic Bedrock Agent.
# Model and execution role are omitted on purpose. Set them when you deploy.
# An omitted model uses a service default that can change.
# system-prompt.md is the prompt. Pass that file as the system prompt text.
# Skill paths are relative to this directory. Copy skills/ with the harness
# or rewrite path before deploy.
# harnessName allows letters, digits, and underscores, at most 40 characters.
";
    fs::write(dir.join("harness.yaml"), with_header(header, &yaml))?;
    fs::write(dir.join("system-prompt.md"), ensure_trailing_nl(&bundle.prompt))?;
    Ok(())
}

#[derive(Serialize)]
struct FoundryFile<'a> {
    kind: &'a str,
    name: String,
    description: String,
    metadata: FoundryMeta,
    instructions: &'a str,
}

#[derive(Serialize)]
struct FoundryMeta {
    tags: Vec<String>,
}

fn write_foundry(catalog: &Catalog, dir: &Path, item: &Item, bundle: &Bundle) -> Result<()> {
    let selection = match item.kind {
        Kind::Role => format!("role:{}", item.name),
        Kind::Pack => format!("pack:{}", item.name),
    };
    let file = FoundryFile {
        kind: "prompt",
        name: foundry_name(item),
        description: describe(catalog, item),
        metadata: FoundryMeta {
            tags: vec!["symkit".into(), item.harness.clone(), selection],
        },
        instructions: &bundle.prompt,
    };
    let yaml = serde_yaml::to_string(&file)?;
    let header = "\
# Generated by symkit. Review before any deploy.
# Microsoft Foundry prompt agent (kind: prompt).
# Direct AgentDefinition for: azd ai agent add <service> --file agent.yaml
# Not an AgentManifest wrapper, not a hosted container, and not a workflow.
# Model and tools are omitted on purpose. Set them when you deploy.
# Skill folders beside this file are inputs for: azd ai skill
# The prompt schema has no skills field.
";
    fs::write(dir.join("agent.yaml"), with_header(header, &yaml))?;
    Ok(())
}

fn notes(target: Target, item: &Item, bundle: &Bundle) -> String {
    let mut out = String::new();
    out.push_str("# Export notes\n\n");
    out.push_str(
        "symkit wrote this directory as a reviewable artifact. It did not deploy, commit, or choose a model.\n\n",
    );
    match target {
        Target::Bedrock => {
            let (name, truncated) = bedrock_name(item);
            out.push_str("## Bedrock\n\n");
            out.push_str(
                "This is an Amazon Bedrock AgentCore harness config. `harness.yaml` uses CreateHarness field names. Classic Bedrock Agents are a different product and are not this format.\n\n",
            );
            out.push_str(
                "`system-prompt.md` is the prompt. CreateHarness takes the system prompt as text. Pass this file when you deploy.\n\n",
            );
            out.push_str(
                "Skill `path` values are relative to this directory (`skills/<name>`). Copy `skills/` with the harness, or rewrite each path before deploy.\n\n",
            );
            out.push_str(&format!("`harnessName` is `{name}`. "));
            if truncated {
                out.push_str("The catalog id was longer than 40 characters, so the name was shortened. ");
            }
            out.push_str(
                "CreateHarness requires an execution role ARN (executionRoleArn). This file omits it. Also omitted: model, memory, tools, gateway, browser, and code interpreter. Set those yourself. An omitted model uses a service default that can change.\n\n",
            );
        }
        Target::Foundry => {
            out.push_str("## Foundry\n\n");
            out.push_str(&format!(
                "This is a Microsoft Foundry prompt agent (`kind: prompt`, name `{}`). It is a direct AgentDefinition for `azd ai agent add <service> --file agent.yaml`. It is not an AgentManifest wrapper, not a hosted container, and not a workflow.\n\n",
                foundry_name(item)
            ));
            out.push_str(
                "The current schema has no skills field. Skill folders beside this file are inputs for `azd ai skill`. They are not function tools.\n\n",
            );
            out.push_str(
                "Omitted: model, tools, connections, toolbox, hosted container, and `azure.yaml` deploy plumbing. Set the model when you deploy.\n\n",
            );
        }
    }

    out.push_str("## Not mapped\n\n");
    out.push_str(
        "- Sub-agents stay as markdown in the prompt. They are not a second harness and not a Foundry workflow.\n",
    );
    if item.resolved.may_spawn.is_empty() {
        out.push_str("- This selection has no may_spawn agents.\n");
    } else {
        out.push_str(&format!(
            "- may_spawn: {}\n",
            item.resolved.may_spawn.join(", ")
        ));
    }
    out.push_str(
        "- Workspace stubs, pack docs, and vendor trees (`.grok`, `.claude`, `.codex`, `.kiro`) are not copied.\n\n",
    );

    out.push_str("## Privilege\n\n");
    out.push_str(&format!(
        "Private packs: {}\n\n",
        listed(&item.resolved.private)
    ));
    out.push_str(&format!(
        "Student-safe packs: {}\n\n",
        listed(&item.resolved.student_safe)
    ));
    if !item.resolved.private.is_empty() {
        out.push_str(
            "Private packs are staff-local. Do not publish those artifacts to student-facing trees.\n\n",
        );
    }
    if item.kind == Kind::Pack {
        out.push_str(
            "This export is one pack plus core rules and always-on skills. Role skills are not included.\n\n",
        );
    }

    out.push_str("## Included\n\n");
    out.push_str(&format!("Skills: {}\n\n", listed(&bundle.skills)));
    out.push_str(&format!("Rules: {}\n\n", listed(&bundle.rules)));
    out.push_str(&format!("Agents: {}\n", listed(&bundle.agents)));
    out
}

fn write_index(dest: &Path, rows: &[(Target, &Item, PathBuf)]) -> Result<()> {
    let mut body = String::from(
        "# symkit export\n\n\
These files are from this command. Earlier artifact directories in this folder stay on disk. \
`index.md` lists this run. Nothing here was deployed or committed.\n\n\
| Target | Kind | Harness | Name | Path |\n\
|:-------|:-----|:--------|:-----|:-----|\n",
    );
    for (target, item, rel) in rows {
        let kind = match item.kind {
            Kind::Role => "role",
            Kind::Pack => "pack",
        };
        body.push_str(&format!(
            "| {} | {kind} | {} | {} | {} |\n",
            target.dir(),
            item.harness,
            item.name,
            posix(rel)
        ));
    }
    fs::create_dir_all(dest)?;
    fs::write(dest.join("index.md"), body)?;
    Ok(())
}

fn describe(catalog: &Catalog, item: &Item) -> String {
    let Ok(harness) = catalog.harness(&item.harness) else {
        return format!("symkit {} {}", item.harness, item.name);
    };
    match item.kind {
        Kind::Role => {
            let base = one_line(&harness.description);
            if base.is_empty() {
                format!("symkit {} role {}", item.harness, item.name)
            } else {
                format!("{}. Role {}.", base.trim_end_matches('.'), item.name)
            }
        }
        Kind::Pack => {
            let pack = harness
                .packages
                .get(&item.name)
                .map(|meta| one_line(&meta.description))
                .unwrap_or_default();
            if pack.is_empty() {
                format!("symkit {} pack {}", item.harness, item.name)
            } else {
                pack
            }
        }
    }
}

fn bedrock_name(item: &Item) -> (String, bool) {
    let raw = match item.kind {
        Kind::Role => format!("{}_{}", item.harness, item.name),
        Kind::Pack => format!("{}_pack_{}", item.harness, item.name),
    };
    fit_bedrock(sanitize(&raw, '_'))
}

fn foundry_name(item: &Item) -> String {
    let raw = match item.kind {
        Kind::Role => format!("{}-{}", item.harness, item.name),
        Kind::Pack => format!("{}-pack-{}", item.harness, item.name),
    };
    sanitize(&raw, '-')
}

fn fit_bedrock(mut name: String) -> (String, bool) {
    let truncated = name.len() > BEDROCK_NAME_MAX;
    if truncated {
        name.truncate(BEDROCK_NAME_MAX);
        while name.ends_with('_') {
            name.pop();
        }
    }
    if name.is_empty() || !name.starts_with(|c: char| c.is_ascii_alphabetic()) {
        name = format!("h_{name}");
        if name.len() > BEDROCK_NAME_MAX {
            name.truncate(BEDROCK_NAME_MAX);
            while name.ends_with('_') {
                name.pop();
            }
        }
    }
    if name.is_empty() {
        name = "symkit".into();
    }
    (name, truncated)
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

fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn listed(names: &[String]) -> String {
    if names.is_empty() {
        "(none)".into()
    } else {
        names.join(", ")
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

fn posix(path: &Path) -> String {
    path.components()
        .map(|component| component.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/")
}

fn path_inside_kit(kit: &Path, dest: &Path) -> bool {
    let Ok(kit) = fs::canonicalize(kit) else {
        return false;
    };
    let dest = absolute_dest(dest);
    match existing_prefix(&dest) {
        Some(path) => path == kit || path.starts_with(&kit),
        None => false,
    }
}

fn absolute_dest(dest: &Path) -> PathBuf {
    if dest.is_absolute() {
        dest.to_path_buf()
    } else {
        env::current_dir()
            .map(|cwd| cwd.join(dest))
            .unwrap_or_else(|_| dest.to_path_buf())
    }
}

fn existing_prefix(path: &Path) -> Option<PathBuf> {
    if path.as_os_str().is_empty() {
        return None;
    }
    if path.exists() {
        return fs::canonicalize(path).ok();
    }
    let name = path.file_name()?;
    let parent = path.parent().filter(|parent| !parent.as_os_str().is_empty())?;
    Some(existing_prefix(parent)?.join(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> (PathBuf, Catalog) {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let catalog = Catalog::load(root.join("catalog.yaml")).expect("catalog");
        (root, catalog)
    }

    fn request(root: &Path, catalog: &Catalog, dest: PathBuf) -> ExportRequest {
        ExportRequest {
            kit_root: root.to_path_buf(),
            dest,
            catalog: catalog.clone(),
            targets: vec!["bedrock".into()],
            harness: None,
            role: None,
            packs: Vec::new(),
            all: false,
            yes: true,
            dry_run: false,
        }
    }

    fn parse_yaml(path: &Path) -> serde_yaml::Value {
        let text = fs::read_to_string(path).unwrap_or_else(|err| panic!("read {}: {err}", path.display()));
        serde_yaml::from_str(&text).unwrap_or_else(|err| panic!("yaml {}: {err}\n{text}", path.display()))
    }

    fn skill_paths(value: &serde_yaml::Value) -> Vec<String> {
        value
            .get("skills")
            .and_then(|skills| skills.as_sequence())
            .map(|seq| {
                seq.iter()
                    .filter_map(|item| item.get("path").and_then(|path| path.as_str()).map(str::to_string))
                    .collect()
            })
            .unwrap_or_default()
    }

    fn assert_absent(value: &serde_yaml::Value, key: &str) {
        assert!(value.get(key).is_none(), "{key} present: {value:?}");
    }

    fn empty_resolve() -> Resolve {
        Resolve {
            harness: String::new(),
            deprecated_harness: None,
            role: String::new(),
            packages: Vec::new(),
            skills: Vec::new(),
            may_spawn: Vec::new(),
            deprecated_skills: Vec::new(),
            private: Vec::new(),
            student_safe: Vec::new(),
            workspace: String::new(),
            prune: Default::default(),
            core_rules: String::new(),
            library_skills: String::new(),
        }
    }

    #[test]
    fn role_export_keeps_staff_and_learner_apart() {
        let (root, catalog) = fixture();
        let dest = tempfile::tempdir().unwrap();
        let mut req = request(&root, &catalog, dest.path().join("out"));
        req.targets = vec!["all".into()];
        req.harness = Some("education".into());
        req.role = Some("instructor".into());
        run(&req).unwrap();

        let bedrock = req.dest.join("bedrock/education/instructor");
        let harness = parse_yaml(&bedrock.join("harness.yaml"));
        assert_eq!(harness["harnessName"], "education_instructor");
        assert_absent(&harness, "model");
        assert_absent(&harness, "executionRoleArn");
        assert_absent(&harness, "tools");
        let paths = skill_paths(&harness);
        assert!(paths.iter().all(|path| path.starts_with("skills/")));
        assert!(paths.iter().any(|path| path == "skills/course-prep"));
        assert!(paths.iter().any(|path| path == "skills/check-citations"));
        assert!(bedrock.join("skills/course-prep/SKILL.md").is_file());
        let prompt = fs::read_to_string(bedrock.join("system-prompt.md")).unwrap();
        assert!(prompt.contains("### secrets"));
        assert!(prompt.contains("### course-prep"));
        assert!(prompt.contains("### materials-author"));
        let notes = fs::read_to_string(bedrock.join("EXPORT_NOTES.md")).unwrap();
        assert!(notes.contains("AgentCore"));
        assert!(notes.contains("executionRoleArn"));
        assert!(notes.contains("may_spawn: materials-author"));

        let agent = parse_yaml(&req.dest.join("foundry/education/instructor/agent.yaml"));
        assert_eq!(agent["kind"], "prompt");
        assert_eq!(agent["name"], "education-instructor");
        assert_absent(&agent, "model");
        assert_absent(&agent, "tools");
        let instructions = agent["instructions"].as_str().unwrap();
        assert!(instructions.contains("### secrets"));
        assert!(req.dest.join("index.md").is_file());

        let learner_dest = dest.path().join("learner");
        let mut learner = request(&root, &catalog, learner_dest.clone());
        learner.harness = Some("teaching".into());
        learner.role = Some("learner".into());
        run(&learner).unwrap();
        let learner_dir = learner_dest.join("bedrock/education/learner");
        assert!(!learner_dir.join("skills/course-prep").exists());
        let learner_yaml = parse_yaml(&learner_dir.join("harness.yaml"));
        assert!(!skill_paths(&learner_yaml).iter().any(|path| path == "skills/course-prep"));
        assert!(skill_paths(&learner_yaml).iter().any(|path| path == "skills/lab-tutor"));
        let learner_prompt = fs::read_to_string(learner_dir.join("system-prompt.md")).unwrap();
        assert!(learner_prompt.contains("### secrets"));
        assert!(!learner_prompt.contains("### materials-author"));
        assert!(!learner_prompt.contains("### course-prep"));
        assert!(!learner_prompt.contains("### evaluate-content"));
    }

    #[test]
    fn pack_export_skips_role_skills() {
        let (root, catalog) = fixture();
        let dest = tempfile::tempdir().unwrap();
        let mut req = request(&root, &catalog, dest.path().join("out"));
        req.targets = vec!["foundry".into()];
        req.harness = Some("education".into());
        req.packs = vec!["learner".into()];
        run(&req).unwrap();

        let dir = req.dest.join("foundry/education/packs/learner");
        assert!(dir.join("agent.yaml").is_file());
        assert!(dir.join("skills/check-citations/SKILL.md").is_file());
        assert!(!dir.join("skills/lab-tutor").exists());
        let notes = fs::read_to_string(dir.join("EXPORT_NOTES.md")).unwrap();
        assert!(notes.contains("Role skills are not included"));
        let agent = parse_yaml(&dir.join("agent.yaml"));
        assert_eq!(agent["kind"], "prompt");
        assert_eq!(agent["name"], "education-pack-learner");
        assert_absent(&agent, "model");
        assert_absent(&agent, "tools");
    }

    #[test]
    fn all_is_one_artifact_per_role() {
        let (root, catalog) = fixture();
        let dest = tempfile::tempdir().unwrap();
        let mut req = request(&root, &catalog, dest.path().join("out"));
        req.all = true;
        run(&req).unwrap();
        assert!(req.dest.join("bedrock/comedy/comedian/harness.yaml").is_file());
        assert!(req.dest.join("bedrock/education/learner/system-prompt.md").is_file());
        assert!(req.dest.join("bedrock/education/instructor/skills/course-prep/SKILL.md").is_file());
        assert!(!req.dest.join("bedrock/education/learner/skills/course-prep").exists());
        assert!(!req.dest.join("bedrock/education/packs").exists());
        let index = fs::read_to_string(req.dest.join("index.md")).unwrap();
        assert!(index.contains("bedrock/comedy/comedian"));
        assert!(index.contains("| role |"));
        assert!(!index.contains("| pack |"));
    }

    #[test]
    fn refuses_destinations_inside_the_kit() {
        let (root, catalog) = fixture();
        let err = run(&request(&root, &catalog, root.clone()))
            .unwrap_err()
            .to_string();
        assert!(err.contains("refusing to export"), "{err}");

        let rel = PathBuf::from("target/symkit-export-refuse");
        let result = run(&request(&root, &catalog, rel.clone()));
        let created = rel.exists();
        let _ = fs::remove_dir_all(&rel);
        let err = result.unwrap_err().to_string();
        assert!(err.contains("refusing to export"), "{err}");
        assert!(!created);
    }

    #[test]
    fn dry_run_writes_nothing_and_mixed_flags_fail() {
        let (root, catalog) = fixture();
        let dest = tempfile::tempdir().unwrap();
        let out = dest.path().join("out");
        let mut req = request(&root, &catalog, out.clone());
        req.harness = Some("education".into());
        req.role = Some("learner".into());
        req.dry_run = true;
        req.yes = false;
        run(&req).unwrap();
        assert!(!out.exists());

        let mut mixed = request(&root, &catalog, dest.path().join("mixed"));
        mixed.all = true;
        mixed.harness = Some("education".into());
        let err = run(&mixed).unwrap_err().to_string();
        assert!(err.contains("--all"), "{err}");

        let mut both = request(&root, &catalog, dest.path().join("both"));
        both.harness = Some("education".into());
        both.role = Some("instructor".into());
        both.packs = vec!["learner".into()];
        let err = run(&both).unwrap_err().to_string();
        assert!(err.contains("--role or --pack"), "{err}");

        let mut unknown = request(&root, &catalog, dest.path().join("unknown"));
        unknown.targets = vec!["gcp".into()];
        unknown.harness = Some("education".into());
        let err = run(&unknown).unwrap_err().to_string();
        assert!(err.contains("unknown export target"), "{err}");
    }

    #[test]
    fn bedrock_name_stays_within_forty_characters() {
        let item = Item {
            kind: Kind::Role,
            harness: "abcdefghij".into(),
            name: "a".repeat(40),
            resolved: empty_resolve(),
        };
        let (name, truncated) = bedrock_name(&item);
        assert!(truncated);
        assert!(name.len() <= BEDROCK_NAME_MAX);
        assert!(name.starts_with(|c: char| c.is_ascii_alphabetic()));
        assert!(name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'));

        let coach = Item {
            kind: Kind::Role,
            harness: "performance".into(),
            name: "performance-coach".into(),
            resolved: empty_resolve(),
        };
        assert_eq!(bedrock_name(&coach).0, "performance_performance_coach");
        assert_eq!(foundry_name(&coach), "performance-performance-coach");
    }
}
