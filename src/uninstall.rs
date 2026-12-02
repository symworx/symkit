// Copyright (c) 2026, Nathaniel T. Berry
// Licensed under the Apache License, Version 2.0.

use std::{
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

use crate::{
    adapters::{
        managed_rel,
        prune_vendors,
    },
    catalog::Catalog,
    error::{
        Error,
        Result,
    },
    gitignore::remove_agent_gitignore_block,
    install::{
        self,
        ManagedSet,
        StateRecord,
    },
    kit::is_kit_root,
};

const POINTER_BEGIN: &str = "<!-- BEGIN symkit harness (do not edit this block) -->";
const CLAUDE_ADAPTER_MARK: &str = "Adapter for Claude Code";

pub struct UninstallRequest {
    pub target: PathBuf,
    pub catalog: Catalog,
    pub yes: bool,
    pub dry_run: bool,
    /// Home install. Refuses to delete whole vendor trees when state has no managed list.
    pub root: bool,
    /// When set on a user install, remove this harness and leave the others.
    pub harness: Option<String>,
}

pub fn run(req: &UninstallRequest) -> Result<()> {
    if is_kit_root(&req.target) {
        return Err(Error::RefuseSelfInstall);
    }
    let state_path = req.target.join(state_rel(&req.catalog));
    let text = fs::read_to_string(&state_path).map_err(|_| {
        Error::Msg(format!(
            "no symkit install in {} (missing {})",
            req.target.display(),
            state_rel(&req.catalog)
        ))
    })?;
    let records = install::parse_state_records(&text);
    if records.is_empty() {
        return Err(Error::Msg(format!(
            "no symkit install in {} (empty {})",
            req.target.display(),
            state_rel(&req.catalog)
        )));
    }
    let selected = select_records(&req.catalog, &records, req.harness.as_deref())?;
    if req.root && selected.iter().any(|rec| rec.managed.is_none()) {
        return Err(Error::Msg(
            "this home install has no managed file list; run install --user once, then uninstall --user".into(),
        ));
    }
    let remaining = remaining_records(&req.catalog, &records, &selected);

    println!("Uninstall: {}", req.target.display());
    if req.root {
        println!("Mode:      user ($HOME)");
    }
    let names: Vec<&str> = selected.iter().map(|rec| rec.harness.as_str()).collect();
    if names.is_empty() || names.iter().all(|name| name.is_empty()) {
        println!("Harness:   (not recorded)");
    } else {
        println!("Harness:   {}", names.join(" "));
    }
    let roles: Vec<&str> = selected
        .iter()
        .map(|rec| rec.role.as_str())
        .filter(|role| !role.is_empty())
        .collect();
    if !roles.is_empty() {
        println!("Role:      {}", roles.join(" "));
    }
    if req.harness.is_some() && !remaining.is_empty() {
        let kept: Vec<&str> = remaining.iter().map(|rec| rec.harness.as_str()).collect();
        println!("Keeps:     {}", kept.join(" "));
    }
    println!("Removes symkit-managed skills, agents, rules, harness pointers, and state.");
    println!("Leaves scaffold, docs, and files symkit did not record.");
    if selected.iter().any(|rec| rec.managed.is_none()) {
        println!("Note:      state has no managed list; removing the agent trees for the recorded adapters.");
    }

    confirm(req)?;

    let overlay = req.catalog.canonical.agents_overlay().to_string();
    if selected.iter().any(|rec| rec.managed.is_none()) {
        let adapters = union_adapters(&selected);
        remove_legacy_trees(&req.target, &adapters)?;
    } else {
        let remove = managed_difference(&union_managed(&selected), &union_managed(&remaining));
        remove_managed(&req.target, &remove)?;
    }
    let wipe_install = remaining.is_empty();
    if req.root {
        install::clear_home_overlay(&req.target, &overlay)?;
    }
    if wipe_install {
        remove_overlay_files(&req.target, &overlay)?;
        install::strip_harness_pointer(&req.target.join(req.catalog.canonical.agents_md()))?;
        install::strip_harness_pointer(&req.target.join(".claude").join("CLAUDE.md"))?;
        install::strip_harness_pointer(&req.target.join(".codex").join("AGENTS.md"))?;
        remove_project_claude_md(&req.target)?;
        remove_agent_gitignore_block(&req.target)?;
        if state_path.is_file() {
            fs::remove_file(&state_path)?;
            println!("  removed {}", state_rel(&req.catalog));
        }
    } else {
        install::write_user_state(&req.target, &req.catalog, &remaining)?;
    }
    let symkit_dir = req.target.join(".symkit");
    if symkit_dir.is_dir() && dir_is_empty(&symkit_dir)? {
        fs::remove_dir(&symkit_dir)?;
        println!("  removed .symkit/");
    }

    println!();
    println!("Done. Open a new session if this was a home install.");
    Ok(())
}

fn confirm(req: &UninstallRequest) -> Result<()> {
    if req.dry_run {
        println!();
        println!("Dry run — no files removed.");
        std::process::exit(0);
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

fn state_rel(catalog: &Catalog) -> String {
    if catalog.canonical.state.is_empty() {
        ".symkit/state.yaml".to_string()
    } else {
        catalog.canonical.state.clone()
    }
}

fn select_records(
    catalog: &Catalog,
    records: &[StateRecord],
    harness: Option<&str>,
) -> Result<Vec<StateRecord>> {
    let Some(name) = harness else {
        return Ok(records.to_vec());
    };
    let canon = catalog.canonical_harness(name);
    let selected: Vec<StateRecord> = records
        .iter()
        .filter(|rec| catalog.canonical_harness(&rec.harness) == canon)
        .cloned()
        .collect();
    if selected.is_empty() {
        return Err(Error::Msg(format!("no user install recorded for harness '{name}'")));
    }
    Ok(selected)
}

fn remaining_records(catalog: &Catalog, records: &[StateRecord], selected: &[StateRecord]) -> Vec<StateRecord> {
    records
        .iter()
        .filter(|rec| {
            !selected
                .iter()
                .any(|chosen| catalog.canonical_harness(&chosen.harness) == catalog.canonical_harness(&rec.harness))
        })
        .cloned()
        .collect()
}

fn union_adapters(records: &[StateRecord]) -> Vec<String> {
    let mut out = Vec::new();
    for rec in records {
        for name in &rec.adapters {
            if !out.iter().any(|existing| existing == name) {
                out.push(name.clone());
            }
        }
    }
    out
}

fn union_managed(records: &[StateRecord]) -> ManagedSet {
    let mut out = ManagedSet::default();
    for rec in records {
        let Some(managed) = &rec.managed else {
            continue;
        };
        out.skills.extend(managed.skills.clone());
        out.agents.extend(managed.agents.clone());
        out.rules.extend(managed.rules.clone());
    }
    out.skills.sort();
    out.skills.dedup();
    out.agents.sort();
    out.agents.dedup();
    out.rules.sort();
    out.rules.dedup();
    out
}

fn managed_difference(remove: &ManagedSet, keep: &ManagedSet) -> ManagedSet {
    ManagedSet {
        skills: subtract(&remove.skills, &keep.skills),
        agents: subtract(&remove.agents, &keep.agents),
        rules: subtract(&remove.rules, &keep.rules),
    }
}

fn subtract(names: &[String], keep: &[String]) -> Vec<String> {
    let mut out: Vec<String> = names
        .iter()
        .filter(|name| !keep.iter().any(|kept| kept == *name))
        .cloned()
        .collect();
    out.sort();
    out.dedup();
    out
}

fn remove_managed(target: &Path, managed: &ManagedSet) -> Result<()> {
    for name in &managed.skills {
        remove_named(target, "skills", name)?;
    }
    for name in &managed.agents {
        remove_named(target, "agents", name)?;
    }
    for name in &managed.rules {
        remove_named(target, "rules", name)?;
    }
    Ok(())
}

fn remove_named(target: &Path, kind: &str, name: &str) -> Result<()> {
    if name.is_empty() {
        return Ok(());
    }
    for vendor in prune_vendors(kind) {
        let Some(rel) = managed_rel(kind, vendor, name) else {
            continue;
        };
        let path = target.join(&rel);
        if !path.exists() {
            continue;
        }
        if path.is_dir() {
            fs::remove_dir_all(&path)?;
        } else {
            fs::remove_file(&path)?;
        }
        println!("  removed {rel}");
    }
    Ok(())
}

fn remove_legacy_trees(target: &Path, adapters: &[String]) -> Result<()> {
    let mut dirs = vec![".agents".to_string()];
    for name in adapters {
        match name.as_str() {
            "grok" => dirs.push(".grok".into()),
            "claude" => dirs.push(".claude".into()),
            "codex" => dirs.push(".codex".into()),
            _ => {}
        }
    }
    for rel in dirs {
        let path = target.join(&rel);
        if path.is_dir() {
            fs::remove_dir_all(&path)?;
            println!("  removed {rel}/");
        }
    }
    Ok(())
}

fn remove_overlay_files(target: &Path, overlay: &str) -> Result<()> {
    let rels = [
        overlay.to_string(),
        format!(".grok/rules/{overlay}"),
        format!(".claude/{overlay}"),
        format!(".codex/{overlay}"),
        format!(".kiro/steering/{overlay}"),
        format!(".kiro/steering/symkit/{overlay}"),
    ];
    for rel in rels {
        let path = target.join(&rel);
        if path.is_file() {
            fs::remove_file(&path)?;
            println!("  removed {rel}");
        }
    }
    Ok(())
}

fn remove_project_claude_md(target: &Path) -> Result<()> {
    let path = target.join("CLAUDE.md");
    if !path.is_file() {
        return Ok(());
    }
    let text = fs::read_to_string(&path)?;
    if text.contains(POINTER_BEGIN) {
        return Ok(());
    }
    if text.contains(CLAUDE_ADAPTER_MARK) && text.contains("symkit") {
        fs::remove_file(&path)?;
        println!("  removed CLAUDE.md");
    }
    Ok(())
}

fn dir_is_empty(path: &Path) -> Result<bool> {
    Ok(fs::read_dir(path)?.next().is_none())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_state_without_managed_list() {
        let text = "harness: education\nrole: instructor\nadapters: [grok]\n";
        let recorded = install::parse_state_records(text);
        assert_eq!(recorded.len(), 1);
        assert!(recorded[0].managed.is_none());
        assert_eq!(recorded[0].adapters, vec!["grok".to_string()]);
    }

    #[test]
    fn managed_uninstall_leaves_unmanaged_skill() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join(".grok/skills/qc-things")).unwrap();
        fs::write(dir.path().join(".grok/skills/qc-things/SKILL.md"), "personal\n").unwrap();
        fs::create_dir_all(dir.path().join(".agents/skills/write-tests")).unwrap();
        fs::write(dir.path().join(".agents/skills/write-tests/SKILL.md"), "kit\n").unwrap();
        fs::create_dir_all(dir.path().join(".grok/skills/write-tests")).unwrap();
        fs::create_dir_all(dir.path().join(".kiro/skills/qc-things")).unwrap();
        fs::write(dir.path().join(".kiro/skills/qc-things/SKILL.md"), "personal\n").unwrap();
        fs::create_dir_all(dir.path().join(".kiro/skills/write-tests")).unwrap();
        fs::write(dir.path().join(".kiro/skills/write-tests/SKILL.md"), "kit\n").unwrap();
        fs::create_dir_all(dir.path().join(".kiro/steering/symkit")).unwrap();
        fs::write(dir.path().join(".kiro/steering/product.md"), "# Product\n").unwrap();
        fs::write(dir.path().join(".kiro/steering/AGENTS-SYMKIT.md"), "overlay\n").unwrap();
        fs::write(dir.path().join(".kiro/steering/symkit/secrets.md"), "secret\n").unwrap();
        fs::create_dir_all(dir.path().join(".kiro/specs")).unwrap();
        fs::write(dir.path().join(".kiro/specs/idea.md"), "spec\n").unwrap();
        fs::create_dir_all(dir.path().join(".symkit")).unwrap();
        fs::write(
            dir.path().join(".symkit/state.yaml"),
            "harness: engineering\nrole: engineer\nadapters: [grok claude codex kiro]\nmanaged_skills: [write-tests]\nmanaged_agents: []\nmanaged_rules: [secrets]\n",
        )
        .unwrap();
        fs::write(
            dir.path().join("AGENTS.md"),
            "# AGENTS.md\n\n<!-- BEGIN symkit harness (do not edit this block) -->\nbody\n<!-- END symkit harness -->\n",
        )
        .unwrap();

        let catalog = Catalog::load(Path::new(env!("CARGO_MANIFEST_DIR")).join("catalog.yaml")).unwrap();
        run(&UninstallRequest {
            target: dir.path().to_path_buf(),
            catalog,
            yes: true,
            dry_run: false,
            root: true,
            harness: None,
        })
        .unwrap();

        assert!(dir.path().join(".grok/skills/qc-things/SKILL.md").is_file());
        assert!(!dir.path().join(".agents/skills/write-tests").exists());
        assert!(!dir.path().join(".grok/skills/write-tests").exists());
        assert!(dir.path().join(".kiro/skills/qc-things/SKILL.md").is_file());
        assert!(!dir.path().join(".kiro/skills/write-tests").exists());
        assert_eq!(
            fs::read_to_string(dir.path().join(".kiro/steering/product.md")).unwrap(),
            "# Product\n"
        );
        assert!(dir.path().join(".kiro/specs/idea.md").is_file());
        assert!(!dir.path().join(".kiro/steering/AGENTS-SYMKIT.md").exists());
        assert!(!dir.path().join(".kiro/steering/symkit/secrets.md").exists());
        assert!(!dir.path().join(".symkit/state.yaml").exists());
        assert!(!dir.path().join("AGENTS.md").exists());
    }
}
