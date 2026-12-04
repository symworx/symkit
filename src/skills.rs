// Copyright (c) 2026, Nathaniel T. Berry
// Licensed under the Apache License, Version 2.0.

//! Copy skill folders between the kit library and `$HOME`.
//!
//! Skills only. No agents, rules, or harness overlay. A project tree is not
//! a target: role installs stay on `symkit install` so a learner tree does
//! not receive staff skills.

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
    adapters::ADAPTER_NAMES,
    catalog::Catalog,
    error::{
        Error,
        Result,
    },
    fsutil::mirror_tree,
    install::{
        self,
        ManagedSet,
        StateRecord,
    },
    kit::is_kit_root,
};

/// State harness id for skills copied to `$HOME` by `export --user --skills`.
pub const SKILL_RECORD: &str = "skills";

const RECORD_ROLE: &str = "library";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// Library → `$HOME` skill trees.
    Export,
    /// `$HOME` skill trees → library.
    Import,
}

pub struct SkillRequest {
    pub kit_root: PathBuf,
    pub home: PathBuf,
    pub catalog: Catalog,
    pub direction: Direction,
    /// Raw `--skills` values (`all`, names, comma-separated).
    pub skills: Vec<String>,
    /// Vendor mirrors for export. `.agents/skills` is always written.
    pub adapters: Vec<String>,
    pub yes: bool,
    pub dry_run: bool,
}

pub fn run(req: &SkillRequest) -> Result<()> {
    if is_kit_root(&req.home) {
        return Err(Error::RefuseSelfInstall);
    }
    if !req.home.is_dir() {
        return Err(Error::TargetNotDir(req.home.clone()));
    }
    let names = resolve_names(req)?;
    preview(req, &names);
    if req.dry_run {
        println!();
        println!("Dry run — no files written.");
        return Ok(());
    }
    confirm(req)?;
    match req.direction {
        Direction::Export => apply_export(req, &names)?,
        Direction::Import => apply_import(req, &names)?,
    }
    println!();
    println!("Done. Open a new session if this updated $HOME.");
    Ok(())
}

fn confirm(req: &SkillRequest) -> Result<()> {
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

fn preview(req: &SkillRequest, names: &[String]) {
    match req.direction {
        Direction::Export => {
            println!("Export skills → {}", req.home.display());
            println!("Library: {}", library_rel(req));
            println!("Skills:  {}", names.join(" "));
            let adapters = if req.adapters.is_empty() {
                "(none)".to_string()
            } else {
                req.adapters.join(" ")
            };
            println!("Adapters: {adapters}");
            for name in names {
                for rel in export_rels(&req.adapters, name) {
                    println!("  {rel}");
                }
            }
            println!("Skills only. No agents, rules, or harness overlay.");
        }
        Direction::Import => {
            println!("Import skills → {}", library_dir(req).display());
            println!("From:    {}", req.home.display());
            println!("Skills:  {}", names.join(" "));
            for name in names {
                if let Ok(src) = import_source(&req.home, name) {
                    println!("  {} → {}/{name}", display_under(&req.home, &src), library_rel(req));
                }
            }
            println!("Writes the kit library. Does not commit.");
        }
    }
}

fn apply_export(req: &SkillRequest, names: &[String]) -> Result<()> {
    let library = library_dir(req);
    println!();
    for name in names {
        let src = library.join(name);
        if !src.is_dir() {
            return Err(Error::UnknownSkill {
                name: name.clone(),
                path: src,
            });
        }
        for rel in export_rels(&req.adapters, name) {
            let dest = req.home.join(&rel);
            let verb = if dest.exists() { "update" } else { "export" };
            mirror_tree(&src, &dest)?;
            println!("  {verb} {rel}");
        }
    }
    record_export(req, names)?;
    Ok(())
}

fn apply_import(req: &SkillRequest, names: &[String]) -> Result<()> {
    let library = library_dir(req);
    fs::create_dir_all(&library)?;
    println!();
    for name in names {
        let src = import_source(&req.home, name)?;
        let dest = library.join(name);
        let verb = if dest.exists() { "update" } else { "import" };
        mirror_tree(&src, &dest)?;
        println!("  {verb} {}/{name}", library_rel(req));
    }
    Ok(())
}

/// Partial export adds names. It does not remove skills left off this command.
fn record_export(req: &SkillRequest, names: &[String]) -> Result<()> {
    let path = req.home.join(state_rel(&req.catalog));
    let text = fs::read_to_string(&path).unwrap_or_default();
    let mut records = install::parse_state_records(&text);
    let mut skills = names.to_vec();
    let mut adapters = req.adapters.clone();
    if let Some(prev) = records.iter().find(|rec| rec.harness == SKILL_RECORD) {
        if let Some(managed) = &prev.managed {
            for name in &managed.skills {
                push_unique(&mut skills, name);
            }
        }
        for name in &prev.adapters {
            push_unique(&mut adapters, name);
        }
    }
    skills.sort();
    skills.dedup();
    let adapters = order_adapters(&adapters);
    install::upsert_record(
        &mut records,
        &req.catalog,
        StateRecord {
            harness: SKILL_RECORD.to_string(),
            role: RECORD_ROLE.to_string(),
            packages: Vec::new(),
            skills: skills.clone(),
            adapters,
            managed: Some(ManagedSet {
                skills,
                agents: Vec::new(),
                rules: Vec::new(),
            }),
        },
    );
    println!();
    install::write_user_state(&req.home, &req.catalog, &records)
}

fn resolve_names(req: &SkillRequest) -> Result<Vec<String>> {
    let (all, mut names) = parse_skill_args(&req.catalog, &req.skills)?;
    if all {
        names = match req.direction {
            Direction::Export => library_skill_names(req)?,
            Direction::Import => user_skill_names(&req.home)?,
        };
    }
    if names.is_empty() {
        return Err(Error::Msg("no skills selected".into()));
    }
    if req.direction == Direction::Export {
        let library = library_dir(req);
        for name in &names {
            let path = library.join(name);
            if !path.is_dir() {
                return Err(Error::UnknownSkill {
                    name: name.clone(),
                    path,
                });
            }
        }
    } else {
        for name in &names {
            import_source(&req.home, name)?;
        }
    }
    Ok(names)
}

fn parse_skill_args(catalog: &Catalog, raw: &[String]) -> Result<(bool, Vec<String>)> {
    let mut all = false;
    let mut names = Vec::new();
    for item in raw {
        for tok in item.split(|c: char| c == ',' || c.is_whitespace()) {
            if tok.is_empty() {
                continue;
            }
            if tok == "all" {
                all = true;
                continue;
            }
            if !valid_skill_name(tok) {
                return Err(Error::Msg(format!("invalid skill name '{tok}'")));
            }
            let canonical = catalog.canonical_skill(tok);
            if let Some(alias) = catalog.library.skill_aliases.get(tok) {
                if alias.deprecated {
                    eprintln!("warn: skill '{tok}' is a deprecated alias for '{canonical}'");
                }
            }
            push_unique(&mut names, canonical);
        }
    }
    if !all && names.is_empty() {
        return Err(Error::Msg("--skills needs all or a skill name".into()));
    }
    if all && !names.is_empty() {
        return Err(Error::Msg("--skills all does not take other skill names".into()));
    }
    names.sort();
    Ok((all, names))
}

fn library_skill_names(req: &SkillRequest) -> Result<Vec<String>> {
    let dir = library_dir(req);
    if !dir.is_dir() {
        return Err(Error::Msg(format!("skill library not found: {}", dir.display())));
    }
    let mut names = Vec::new();
    for entry in fs::read_dir(&dir)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if valid_skill_name(&name) {
                names.push(name);
            }
        }
    }
    if names.is_empty() {
        return Err(Error::Msg(format!("no skills in {}", dir.display())));
    }
    names.sort();
    Ok(names)
}

fn user_skill_names(home: &Path) -> Result<Vec<String>> {
    let mut names = Vec::new();
    for rel in [".agents/skills", ".grok/skills"] {
        let dir = home.join(rel);
        if !dir.is_dir() {
            continue;
        }
        for entry in fs::read_dir(&dir)? {
            let entry = entry?;
            if !entry.file_type()?.is_dir() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            if valid_skill_name(&name) && entry.path().join("SKILL.md").is_file() {
                push_unique(&mut names, &name);
            }
        }
    }
    if names.is_empty() {
        return Err(Error::Msg(format!(
            "no skills with SKILL.md under {} or {}",
            home.join(".agents/skills").display(),
            home.join(".grok/skills").display()
        )));
    }
    names.sort();
    Ok(names)
}

fn import_source(home: &Path, name: &str) -> Result<PathBuf> {
    for rel in [format!(".agents/skills/{name}"), format!(".grok/skills/{name}")] {
        let path = home.join(&rel);
        if path.join("SKILL.md").is_file() {
            return Ok(path);
        }
    }
    Err(Error::Msg(format!(
        "skill '{name}' not found under {} or {}",
        home.join(".agents/skills").display(),
        home.join(".grok/skills").display()
    )))
}

fn export_rels(adapters: &[String], name: &str) -> Vec<String> {
    let mut rels = vec![format!(".agents/skills/{name}")];
    for adapter in adapters {
        let Some(vendor) = vendor_root(adapter) else {
            continue;
        };
        rels.push(format!("{vendor}/skills/{name}"));
    }
    rels
}

fn vendor_root(adapter: &str) -> Option<&'static str> {
    match adapter {
        "grok" => Some(".grok"),
        "claude" => Some(".claude"),
        "codex" => Some(".codex"),
        "kiro" => Some(".kiro"),
        _ => None,
    }
}

fn library_dir(req: &SkillRequest) -> PathBuf {
    req.kit_root.join(library_rel(req))
}

fn library_rel(req: &SkillRequest) -> &str {
    if req.catalog.library.skills.is_empty() {
        "core/library/skills"
    } else {
        &req.catalog.library.skills
    }
}

fn state_rel(catalog: &Catalog) -> String {
    if catalog.canonical.state.is_empty() {
        ".symkit/state.yaml".to_string()
    } else {
        catalog.canonical.state.clone()
    }
}

fn order_adapters(names: &[String]) -> Vec<String> {
    ADAPTER_NAMES
        .iter()
        .filter(|name| names.iter().any(|have| have == *name))
        .map(|name| (*name).to_string())
        .collect()
}

fn push_unique(list: &mut Vec<String>, name: &str) {
    if !list.iter().any(|existing| existing == name) {
        list.push(name.to_string());
    }
}

fn valid_skill_name(name: &str) -> bool {
    !name.is_empty()
        && name != "."
        && name != ".."
        && !name.contains(['/', '\\', '.'])
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

fn display_under(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .map(|rel| rel.display().to_string())
        .unwrap_or_else(|_| path.display().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repo_catalog() -> Catalog {
        Catalog::load(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("catalog.yaml")).unwrap()
    }

    fn req(home: &Path, direction: Direction, skills: Vec<String>, adapters: Vec<String>) -> SkillRequest {
        SkillRequest {
            kit_root: PathBuf::from(env!("CARGO_MANIFEST_DIR")),
            home: home.to_path_buf(),
            catalog: repo_catalog(),
            direction,
            skills,
            adapters,
            yes: true,
            dry_run: false,
        }
    }

    #[test]
    fn export_writes_canonical_and_selected_adapter() {
        let home = tempfile::tempdir().unwrap();
        fs::create_dir_all(home.path().join(".grok/skills/personal")).unwrap();
        fs::write(home.path().join(".grok/skills/personal/SKILL.md"), "mine\n").unwrap();
        run(&req(
            home.path(),
            Direction::Export,
            vec!["write-tests,pre-merge-check".into()],
            vec!["grok".into()],
        ))
        .unwrap();
        assert!(home.path().join(".agents/skills/write-tests/SKILL.md").is_file());
        assert!(home.path().join(".grok/skills/pre-merge-check/SKILL.md").is_file());
        assert!(!home.path().join(".claude/skills/write-tests").exists());
        assert!(!home.path().join(".agents/agents").exists());
        assert_eq!(
            fs::read_to_string(home.path().join(".grok/skills/personal/SKILL.md")).unwrap(),
            "mine\n"
        );
        let state = fs::read_to_string(home.path().join(".symkit/state.yaml")).unwrap();
        assert!(state.contains("harness: skills"));
        assert!(state.contains("write-tests"));
        assert!(state.contains("pre-merge-check"));
        assert!(!state.contains("managed_agents: [engineer]"));
    }

    #[test]
    fn export_is_additive() {
        let home = tempfile::tempdir().unwrap();
        let first = req(
            home.path(),
            Direction::Export,
            vec!["write-tests".into()],
            vec!["grok".into()],
        );
        run(&first).unwrap();
        run(&req(
            home.path(),
            Direction::Export,
            vec!["lab-tutor".into()],
            vec!["claude".into()],
        ))
        .unwrap();
        assert!(home.path().join(".agents/skills/write-tests/SKILL.md").is_file());
        assert!(home.path().join(".agents/skills/lab-tutor/SKILL.md").is_file());
        assert!(home.path().join(".grok/skills/write-tests/SKILL.md").is_file());
        assert!(home.path().join(".claude/skills/lab-tutor/SKILL.md").is_file());
        let state = fs::read_to_string(home.path().join(".symkit/state.yaml")).unwrap();
        assert!(state.contains("write-tests"));
        assert!(state.contains("lab-tutor"));
        assert!(state.contains("grok"));
        assert!(state.contains("claude"));
    }

    #[test]
    fn export_alias_uses_canonical_directory() {
        let home = tempfile::tempdir().unwrap();
        run(&req(
            home.path(),
            Direction::Export,
            vec!["repro-check".into()],
            Vec::new(),
        ))
        .unwrap();
        assert!(
            home.path()
                .join(".agents/skills/reproducibility-check/SKILL.md")
                .is_file()
        );
        assert!(!home.path().join(".agents/skills/repro-check").exists());
    }

    #[test]
    fn export_all_includes_learner_and_instructor_skills() {
        let home = tempfile::tempdir().unwrap();
        run(&req(home.path(), Direction::Export, vec!["all".into()], Vec::new())).unwrap();
        assert!(home.path().join(".agents/skills/lab-tutor/SKILL.md").is_file());
        assert!(home.path().join(".agents/skills/course-prep/SKILL.md").is_file());
        assert!(home.path().join(".agents/skills/pre-merge-check/SKILL.md").is_file());
        assert!(!home.path().join(".grok/skills/lab-tutor").exists());
    }

    #[test]
    fn export_rejects_unknown_and_mixed_all() {
        let home = tempfile::tempdir().unwrap();
        let missing = run(&req(
            home.path(),
            Direction::Export,
            vec!["not-a-skill".into()],
            Vec::new(),
        ));
        assert!(missing.unwrap_err().to_string().contains("not-a-skill"));
        let mixed = run(&req(
            home.path(),
            Direction::Export,
            vec!["all,write-tests".into()],
            Vec::new(),
        ));
        assert!(mixed.unwrap_err().to_string().contains("--skills all"));
    }

    #[test]
    fn export_refuses_kit_home() {
        let err = run(&req(
            Path::new(env!("CARGO_MANIFEST_DIR")),
            Direction::Export,
            vec!["write-tests".into()],
            Vec::new(),
        ));
        assert!(err.unwrap_err().to_string().contains("symkit repo"));
    }

    #[test]
    fn dry_run_writes_nothing() {
        let home = tempfile::tempdir().unwrap();
        let mut request = req(home.path(), Direction::Export, vec!["write-tests".into()], Vec::new());
        request.dry_run = true;
        run(&request).unwrap();
        assert!(!home.path().join(".agents/skills/write-tests").exists());
        assert!(!home.path().join(".symkit/state.yaml").is_file());
    }

    #[test]
    fn import_prefers_agents_and_falls_back_to_grok() {
        let kit = tempfile::tempdir().unwrap();
        let home = tempfile::tempdir().unwrap();
        fs::write(
            kit.path().join("catalog.yaml"),
            "library:\n  skills: core/library/skills\ncanonical:\n  state: .symkit/state.yaml\n",
        )
        .unwrap();
        let agents = home.path().join(".agents/skills/from-agents");
        fs::create_dir_all(&agents).unwrap();
        fs::write(agents.join("SKILL.md"), "agents\n").unwrap();
        let grok_same = home.path().join(".grok/skills/from-agents");
        fs::create_dir_all(&grok_same).unwrap();
        fs::write(grok_same.join("SKILL.md"), "grok\n").unwrap();
        let grok_only = home.path().join(".grok/skills/from-grok");
        fs::create_dir_all(&grok_only).unwrap();
        fs::write(grok_only.join("SKILL.md"), "only\n").unwrap();

        let catalog = Catalog::load(kit.path().join("catalog.yaml")).unwrap();
        run(&SkillRequest {
            kit_root: kit.path().to_path_buf(),
            home: home.path().to_path_buf(),
            catalog,
            direction: Direction::Import,
            skills: vec!["from-agents,from-grok".into()],
            adapters: Vec::new(),
            yes: true,
            dry_run: false,
        })
        .unwrap();
        let root = kit.path().join("core/library/skills");
        assert_eq!(
            fs::read_to_string(root.join("from-agents/SKILL.md")).unwrap(),
            "agents\n"
        );
        assert_eq!(fs::read_to_string(root.join("from-grok/SKILL.md")).unwrap(), "only\n");
    }

    #[test]
    fn import_all_reads_both_trees() {
        let kit = tempfile::tempdir().unwrap();
        let home = tempfile::tempdir().unwrap();
        fs::write(kit.path().join("catalog.yaml"), "library:\n  skills: skills\n").unwrap();
        fs::create_dir_all(home.path().join(".agents/skills/one")).unwrap();
        fs::write(home.path().join(".agents/skills/one/SKILL.md"), "1\n").unwrap();
        fs::create_dir_all(home.path().join(".grok/skills/two")).unwrap();
        fs::write(home.path().join(".grok/skills/two/SKILL.md"), "2\n").unwrap();
        let catalog = Catalog::load(kit.path().join("catalog.yaml")).unwrap();
        run(&SkillRequest {
            kit_root: kit.path().to_path_buf(),
            home: home.path().to_path_buf(),
            catalog,
            direction: Direction::Import,
            skills: vec!["all".into()],
            adapters: Vec::new(),
            yes: true,
            dry_run: false,
        })
        .unwrap();
        assert!(kit.path().join("skills/one/SKILL.md").is_file());
        assert!(kit.path().join("skills/two/SKILL.md").is_file());
    }
}
