// Copyright (c) 2026, Nathaniel T. Berry
// Licensed under the Apache License, Version 2.0.

//! `symkit export`: choose the artifacts and write them.

use std::{
    env,
    fs,
    io::{
        self,
        IsTerminal,
        Write,
    },
    path::{
        Path,
        PathBuf,
    },
};

use super::{
    Bundle,
    Item,
    Kind,
    Target,
    bedrock,
    bundle,
    foundry,
};
use crate::{
    catalog::{
        Catalog,
        Harness,
        PruneSpec,
        RoleSpec,
    },
    error::{
        Error,
        Result,
    },
    fsutil::merge_tree,
    kit::is_kit_root,
};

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
        return Err(Error::Msg("refusing to export into the symkit repo itself".into()));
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
        targets.iter().map(|target| target.dir()).collect::<Vec<_>>().join(" ")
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
        println!("Private packs are staff-local. Do not publish those artifacts to student-facing trees.");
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
        return Err(Error::Msg("pass --to bedrock, --to foundry, or --to all".into()));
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
        return Err(Error::Msg("pass --to bedrock, --to foundry, or --to all".into()));
    }
    Ok(out)
}

fn selections(req: &ExportRequest) -> Result<Vec<Item>> {
    if req.all {
        if req.harness.is_some() || req.role.is_some() || !req.packs.is_empty() {
            return Err(Error::Msg("--all does not take --harness, --role, or --pack".into()));
        }
        let mut items = Vec::new();
        for (harness, spec) in &req.catalog.harnesses {
            if spec.status != "active" {
                continue;
            }
            for role in distinct_role_names(spec) {
                items.push(role_item(&req.catalog, harness, &role)?);
            }
        }
        if items.is_empty() {
            return Err(Error::Msg("catalog has no active harness roles to export".into()));
        }
        return Ok(items);
    }

    let Some(harness) = req.harness.as_deref() else {
        return Err(Error::Msg("pass --harness, or --all for every active role".into()));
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
            let resolved = req.catalog.resolve(harness, None, std::slice::from_ref(pack))?;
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
    for role in distinct_role_names(spec) {
        items.push(role_item(&req.catalog, harness, &role)?);
    }
    Ok(items)
}

/// Packages, skills, spawn list, and prune list. Two role ids with the same
/// signature install the same artifact.
type RoleSignature = (Vec<String>, Vec<String>, Vec<String>, PruneSpec);

fn role_signature(spec: &Harness, name: &str, role: &RoleSpec) -> RoleSignature {
    (
        role.packages().to_vec(),
        role.skills().to_vec(),
        role.may_spawn().to_vec(),
        spec.prune.get(name).cloned().unwrap_or_default(),
    )
}

/// Longest id wins. Equal length prefers `default_role`, then the earlier name.
fn pick_role<'a>(spec: &'a Harness, names: &[&'a str]) -> &'a str {
    names
        .iter()
        .copied()
        .max_by(|left, right| {
            left.len()
                .cmp(&right.len())
                .then((*left == spec.default_role).cmp(&(*right == spec.default_role)))
                .then(right.cmp(left))
        })
        .unwrap_or("")
}

fn distinct_role_names(spec: &Harness) -> Vec<String> {
    let mut groups: Vec<(RoleSignature, Vec<&str>)> = Vec::new();
    for (name, role) in &spec.roles {
        let signature = role_signature(spec, name, role);
        if let Some((_, names)) = groups.iter_mut().find(|(existing, _)| existing == &signature) {
            names.push(name);
        } else {
            groups.push((signature, vec![name.as_str()]));
        }
    }
    let mut names: Vec<String> = groups
        .iter()
        .map(|(_, group)| pick_role(spec, group).to_string())
        .collect();
    names.sort();
    names
}

fn canonical_role_name(spec: &Harness, role: &str) -> String {
    let Some(wanted) = spec.roles.get(role) else {
        return role.to_string();
    };
    let signature = role_signature(spec, role, wanted);
    let names: Vec<&str> = spec
        .roles
        .iter()
        .filter(|(name, other)| role_signature(spec, name, other) == signature)
        .map(|(name, _)| name.as_str())
        .collect();
    pick_role(spec, &names).to_string()
}

fn role_item(catalog: &Catalog, harness: &str, role: &str) -> Result<Item> {
    let spec = catalog.harness(harness)?;
    let role = canonical_role_name(spec, role);
    let resolved = catalog.resolve(harness, Some(&role), &[])?;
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
    PathBuf::from(target.dir()).join(&item.harness).join(slot)
}

fn write_item(kit: &Path, catalog: &Catalog, target: Target, item: &Item, dir: &Path) -> Result<()> {
    let bundle = bundle::build_bundle(kit, catalog, item)?;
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
        Target::Bedrock => bedrock::write_bedrock(dir, item, &bundle)?,
        Target::Foundry => foundry::write_foundry(catalog, dir, item, &bundle)?,
    }
    fs::write(dir.join("EXPORT_NOTES.md"), notes(target, item, &bundle))?;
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
            let (name, truncated) = bedrock::bedrock_name(item);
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
                foundry::foundry_name(item)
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
        out.push_str(&format!("- may_spawn: {}\n", item.resolved.may_spawn.join(", ")));
    }
    out.push_str(
        "- Workspace stubs, pack docs, and vendor trees (`.grok`, `.claude`, `.codex`, `.kiro`) are not copied.\n\n",
    );

    out.push_str("## Privilege\n\n");
    out.push_str(&format!("Private packs: {}\n\n", listed(&item.resolved.private)));
    out.push_str(&format!(
        "Student-safe packs: {}\n\n",
        listed(&item.resolved.student_safe)
    ));
    if !item.resolved.private.is_empty() {
        out.push_str("Private packs are staff-local. Do not publish those artifacts to student-facing trees.\n\n");
    }
    if item.kind == Kind::Pack {
        out.push_str("This export is one pack plus core rules and always-on skills. Role skills are not included.\n\n");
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

fn listed(names: &[String]) -> String {
    if names.is_empty() {
        "(none)".into()
    } else {
        names.join(", ")
    }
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
        return fs::canonicalize(".").ok();
    }
    if path.exists() {
        return fs::canonicalize(path).ok();
    }
    let name = path.file_name()?;
    let parent = path.parent().unwrap_or(Path::new(""));
    Some(existing_prefix(parent)?.join(name))
}

#[cfg(test)]
mod tests {
    use std::{
        fs,
        path::{
            Path,
            PathBuf,
        },
    };

    use super::{
        ExportRequest,
        run,
    };
    use crate::catalog::Catalog;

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
        assert!(
            !skill_paths(&learner_yaml)
                .iter()
                .any(|path| path == "skills/course-prep")
        );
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
        assert!(
            req.dest
                .join("bedrock/education/instructor/skills/course-prep/SKILL.md")
                .is_file()
        );
        assert!(!req.dest.join("bedrock/education/learner/skills/course-prep").exists());
        assert!(!req.dest.join("bedrock/education/packs").exists());
        let index = fs::read_to_string(req.dest.join("index.md")).unwrap();
        assert!(index.contains("bedrock/comedy/comedian"));
        assert!(index.contains("| role |"));
        assert!(!index.contains("| pack |"));
        assert!(!req.dest.join("bedrock/education/faculty").exists());
        assert!(!req.dest.join("bedrock/engineering/swe").exists());
        assert!(!req.dest.join("bedrock/finance/fa").exists());
        assert!(!req.dest.join("bedrock/finance/cpa").exists());
        assert!(!req.dest.join("bedrock/performance/coach").exists());
        let coach = parse_yaml(&req.dest.join("bedrock/performance/performance-coach/harness.yaml"));
        assert_eq!(coach["harnessName"], "performance_coach");
        let advisor = parse_yaml(&req.dest.join("bedrock/finance/financial-advisor/harness.yaml"));
        assert_eq!(advisor["harnessName"], "finance_financial_advisor");
        assert!(req.dest.join("bedrock/characters/santa/system-prompt.md").is_file());
        assert!(
            req.dest
                .join("bedrock/household/storyteller/system-prompt.md")
                .is_file()
        );
    }

    #[test]
    fn characters_santa_prompt_is_one_voice() {
        let (root, catalog) = fixture();
        let dest = tempfile::tempdir().unwrap();
        let mut req = request(&root, &catalog, dest.path().join("out"));
        req.harness = Some("characters".into());
        req.role = Some("santa".into());
        run(&req).unwrap();

        let dir = req.dest.join("bedrock/characters/santa");
        let yaml = parse_yaml(&dir.join("harness.yaml"));
        assert_eq!(yaml["harnessName"], "characters_santa");
        let prompt = fs::read_to_string(dir.join("system-prompt.md")).unwrap();
        assert!(prompt.contains("# Santa"));
        assert!(prompt.contains("### visitor"));
        assert!(!prompt.contains("# Easter bunny"));
        assert!(!prompt.contains("# Head elf"));
        assert!(!prompt.contains("# NORAD command center"));
        assert!(!prompt.contains("# Tooth fairy"));
        assert!(!prompt.contains("# Au pair"));
        assert!(dir.join("skills/check-citations/SKILL.md").is_file());
    }

    #[test]
    fn alias_role_writes_the_longer_id() {
        let (root, catalog) = fixture();
        let dest = tempfile::tempdir().unwrap();
        let mut req = request(&root, &catalog, dest.path().join("out"));
        req.harness = Some("performance".into());
        req.role = Some("coach".into());
        run(&req).unwrap();
        let dir = req.dest.join("bedrock/performance/performance-coach");
        assert!(dir.join("harness.yaml").is_file());
        assert!(!req.dest.join("bedrock/performance/coach").exists());
        let harness = parse_yaml(&dir.join("harness.yaml"));
        assert_eq!(harness["harnessName"], "performance_coach");
    }

    #[test]
    fn refuses_destinations_inside_the_kit() {
        let (root, catalog) = fixture();
        let err = run(&request(&root, &catalog, root.clone())).unwrap_err().to_string();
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
}
