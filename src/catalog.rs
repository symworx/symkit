// Copyright (c) 2026, Nathaniel T. Berry
// Licensed under the Apache License, Version 2.0.

use std::{
    collections::BTreeMap,
    fs,
    path::{
        Component,
        Path,
        PathBuf,
    },
};

use serde::Deserialize;

use crate::error::{
    Error,
    Result,
};

#[derive(Debug, Clone, Deserialize)]
pub struct Catalog {
    #[serde(default)]
    pub version: u32,
    #[serde(default)]
    pub kit: KitMeta,
    #[serde(default)]
    pub adapters: AdaptersConfig,
    #[serde(default)]
    pub canonical: Canonical,
    #[serde(default)]
    pub library: Library,
    #[serde(default)]
    pub core: CorePaths,
    #[serde(default)]
    pub harnesses: BTreeMap<String, Harness>,
    /// Old harness id → canonical harness. One tree on disk.
    #[serde(default)]
    pub harness_aliases: BTreeMap<String, HarnessAlias>,
    #[serde(default)]
    pub policies: Policies,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct KitMeta {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub description: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct AdaptersConfig {
    #[serde(default)]
    pub default: Vec<String>,
    #[serde(default)]
    pub all: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Canonical {
    #[serde(default = "default_agents_md")]
    pub agents_md: String,
    #[serde(default = "default_agents_overlay")]
    pub agents_overlay: String,
    #[serde(default = "default_state")]
    pub state: String,
}

impl Default for Canonical {
    fn default() -> Self {
        Self {
            agents_md: default_agents_md(),
            agents_overlay: default_agents_overlay(),
            state: default_state(),
        }
    }
}

fn default_agents_md() -> String {
    "AGENTS.md".into()
}

fn default_agents_overlay() -> String {
    "AGENTS-SYMKIT.md".into()
}

fn default_state() -> String {
    ".symkit/state.yaml".into()
}

impl Canonical {
    pub fn agents_md(&self) -> &str {
        if self.agents_md.is_empty() {
            "AGENTS.md"
        } else {
            &self.agents_md
        }
    }

    pub fn agents_overlay(&self) -> &str {
        if self.agents_overlay.is_empty() {
            "AGENTS-SYMKIT.md"
        } else {
            &self.agents_overlay
        }
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Library {
    #[serde(default)]
    pub skills: String,
    /// Old skill name → canonical skill. One body on disk.
    #[serde(default)]
    pub skill_aliases: BTreeMap<String, SkillAlias>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct SkillAlias {
    pub target: String,
    #[serde(default)]
    pub deprecated: bool,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct HarnessAlias {
    pub target: String,
    #[serde(default)]
    pub deprecated: bool,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Policies {
    #[serde(default)]
    pub presets: BTreeMap<String, PolicyPreset>,
    #[serde(default)]
    pub overlays: BTreeMap<String, String>,
    #[serde(default)]
    pub use_cases: BTreeMap<String, PolicyUseCase>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct PolicyPreset {
    #[serde(default)]
    pub surface: String,
    #[serde(default)]
    pub path: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct PolicyUseCase {
    #[serde(default)]
    pub description: String,
    pub learner: PolicyAudience,
    pub instructor: PolicyAudience,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct PolicyAudience {
    #[serde(default)]
    pub network: String,
    #[serde(default)]
    pub filesystem: String,
    #[serde(default)]
    pub mcp: String,
    #[serde(default)]
    pub overlay: Vec<String>,
}

/// Preset paths a use case assigns to one audience, plus overlay slots.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PolicySelection {
    pub network: String,
    pub filesystem: String,
    pub mcp: String,
    pub overlay: Vec<String>,
}

const POLICY_SURFACES: &[&str] = &["network", "filesystem", "mcp"];

#[derive(Debug, Clone, Default, Deserialize)]
pub struct CorePaths {
    #[serde(default)]
    pub rules: String,
    #[serde(default)]
    pub always_skills: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum RoleSpec {
    Packages(Vec<String>),
    Assign(RoleAssign),
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct RoleAssign {
    #[serde(default)]
    pub packages: Vec<String>,
    #[serde(default)]
    pub skills: Vec<String>,
    /// Agent filename stems this role's session may spawn. Leaves stay empty.
    #[serde(default)]
    pub may_spawn: Vec<String>,
}

impl RoleSpec {
    pub fn packages(&self) -> &[String] {
        match self {
            RoleSpec::Packages(v) => v,
            RoleSpec::Assign(a) => &a.packages,
        }
    }

    pub fn skills(&self) -> &[String] {
        match self {
            RoleSpec::Packages(_) => &[],
            RoleSpec::Assign(a) => &a.skills,
        }
    }

    pub fn may_spawn(&self) -> &[String] {
        match self {
            RoleSpec::Packages(_) => &[],
            RoleSpec::Assign(a) => &a.may_spawn,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Harness {
    #[serde(default = "default_status")]
    pub status: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub default_role: String,
    #[serde(default)]
    pub workspace: String,
    /// Offer a local `migration-docs/` dump dir (PDF/DOCX import).
    #[serde(default)]
    pub offer_migration_docs: bool,
    #[serde(default)]
    pub templates: BTreeMap<String, DocTemplate>,
    #[serde(default)]
    pub packages: BTreeMap<String, PackageMeta>,
    #[serde(default)]
    pub roles: BTreeMap<String, RoleSpec>,
    #[serde(default)]
    pub prune: BTreeMap<String, PruneSpec>,
}

fn default_status() -> String {
    "active".into()
}

#[derive(Debug, Clone, Deserialize)]
pub struct DocTemplate {
    pub path: String,
    #[serde(default)]
    pub dest: String,
}

impl DocTemplate {
    pub fn dest_name(&self) -> &str {
        if self.dest.is_empty() {
            Path::new(&self.path)
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("doc.md")
        } else {
            &self.dest
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct PackageMeta {
    #[serde(default)]
    pub description: String,
    pub path: String,
    #[serde(default)]
    pub student_safe: bool,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq, Eq)]
pub struct PruneSpec {
    #[serde(default)]
    pub skills: Vec<String>,
    #[serde(default)]
    pub agents: Vec<String>,
    #[serde(default)]
    pub rules: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Resolve {
    pub harness: String,
    /// Set when the requested id was a deprecated alias. Install records `harness`.
    pub deprecated_harness: Option<String>,
    pub role: String,
    pub packages: Vec<String>,
    pub skills: Vec<String>,
    pub may_spawn: Vec<String>,
    /// Alias names requested by this role. Install still uses `skills`.
    pub deprecated_skills: Vec<String>,
    pub private: Vec<String>,
    pub student_safe: Vec<String>,
    pub workspace: String,
    pub prune: PruneSpec,
    pub core_rules: String,
    pub library_skills: String,
}

impl Catalog {
    pub fn load(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        if !path.is_file() {
            return Err(Error::CatalogMissing(path.to_path_buf()));
        }
        let text = fs::read_to_string(path)?;
        let cat: Self = serde_yaml::from_str(&text)?;
        let kit = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        cat.check_policies(kit)?;
        Ok(cat)
    }

    /// Preset files must exist inside the kit. Overlay slots may be absent.
    pub fn check_policies(&self, kit: &Path) -> Result<()> {
        for (id, preset) in &self.policies.presets {
            if !POLICY_SURFACES.contains(&preset.surface.as_str()) {
                return Err(Error::PolicySurface {
                    name: id.clone(),
                    surface: preset.surface.clone(),
                });
            }
            let full = policy_rel(kit, &preset.path)?;
            if !full.is_file() {
                return Err(Error::PolicyMissing(preset.path.clone()));
            }
        }
        for (surface, rel) in &self.policies.overlays {
            if !POLICY_SURFACES.contains(&surface.as_str()) {
                return Err(Error::PolicySurface {
                    name: surface.clone(),
                    surface: surface.clone(),
                });
            }
            policy_rel(kit, rel)?;
        }
        for (name, case) in &self.policies.use_cases {
            self.check_policy_audience(name, "learner", &case.learner)?;
            self.check_policy_audience(name, "instructor", &case.instructor)?;
        }
        Ok(())
    }

    fn check_policy_audience(&self, use_case: &str, audience: &str, spec: &PolicyAudience) -> Result<()> {
        for (slot, id) in [
            ("network", spec.network.as_str()),
            ("filesystem", spec.filesystem.as_str()),
            ("mcp", spec.mcp.as_str()),
        ] {
            let preset = self
                .policies
                .presets
                .get(id)
                .ok_or_else(|| Error::UnknownPolicyPreset {
                    name: id.to_string(),
                    known: join_keys(&self.policies.presets),
                })?;
            if preset.surface != slot {
                return Err(Error::PolicySlot {
                    name: id.to_string(),
                    surface: preset.surface.clone(),
                    use_case: use_case.to_string(),
                    audience: audience.to_string(),
                    slot: slot.to_string(),
                });
            }
        }
        for name in &spec.overlay {
            if !self.policies.overlays.contains_key(name) {
                return Err(Error::PolicyOverlay {
                    use_case: use_case.to_string(),
                    audience: audience.to_string(),
                    name: name.clone(),
                });
            }
        }
        Ok(())
    }

    /// Paths for one audience of a use case. Names come from the catalog.
    pub fn policy_selection(&self, use_case: &str, audience: &str) -> Result<PolicySelection> {
        let case = self
            .policies
            .use_cases
            .get(use_case)
            .ok_or_else(|| Error::UnknownPolicyUseCase {
                name: use_case.to_string(),
                known: join_keys(&self.policies.use_cases),
            })?;
        let spec = match audience {
            "learner" => &case.learner,
            "instructor" => &case.instructor,
            other => {
                return Err(Error::Msg(format!(
                    "policy audience '{other}' is not learner or instructor"
                )));
            }
        };
        let path_of = |id: &str| {
            self.policies
                .presets
                .get(id)
                .map(|preset| preset.path.clone())
                .ok_or_else(|| Error::UnknownPolicyPreset {
                    name: id.to_string(),
                    known: join_keys(&self.policies.presets),
                })
        };
        let mut overlay = Vec::new();
        for name in &spec.overlay {
            let rel = self.policies.overlays.get(name).ok_or_else(|| Error::PolicyOverlay {
                use_case: use_case.to_string(),
                audience: audience.to_string(),
                name: name.clone(),
            })?;
            overlay.push(rel.clone());
        }
        Ok(PolicySelection {
            network: path_of(&spec.network)?,
            filesystem: path_of(&spec.filesystem)?,
            mcp: path_of(&spec.mcp)?,
            overlay,
        })
    }

    pub fn format_policies(&self, only: Option<&str>) -> Result<String> {
        if let Some(name) = only {
            let case = self
                .policies
                .use_cases
                .get(name)
                .ok_or_else(|| Error::UnknownPolicyUseCase {
                    name: name.to_string(),
                    known: join_keys(&self.policies.use_cases),
                })?;
            return Ok(self.format_one_policy(name, case));
        }
        let mut rows = Vec::new();
        for (id, preset) in &self.policies.presets {
            rows.push(vec![id.clone(), preset.surface.clone(), preset.path.clone()]);
        }
        let mut out = aligned_table(&["PRESET", "SURFACE", "PATH"], &rows);
        for (name, case) in &self.policies.use_cases {
            out.push('\n');
            out.push_str(&self.format_one_policy(name, case));
        }
        Ok(out)
    }

    fn format_one_policy(&self, name: &str, case: &PolicyUseCase) -> String {
        let mut out = format!("USE_CASE={name}\n");
        if !case.description.is_empty() {
            out.push_str(&format!("DESCRIPTION={}\n", case.description));
        }
        out.push_str("AUDIENCE\tSURFACE\tPRESET\tPATH\n");
        for audience in ["learner", "instructor"] {
            let spec = if audience == "learner" {
                &case.learner
            } else {
                &case.instructor
            };
            for (slot, id) in [
                ("network", spec.network.as_str()),
                ("filesystem", spec.filesystem.as_str()),
                ("mcp", spec.mcp.as_str()),
            ] {
                let path = self
                    .policies
                    .presets
                    .get(id)
                    .map(|preset| preset.path.as_str())
                    .unwrap_or("");
                out.push_str(&format!("{audience}\t{slot}\t{id}\t{path}\n"));
            }
            for overlay_name in &spec.overlay {
                let path = self
                    .policies
                    .overlays
                    .get(overlay_name)
                    .map(String::as_str)
                    .unwrap_or("");
                out.push_str(&format!("{audience}\toverlay\t{overlay_name}\t{path}\n"));
            }
        }
        out
    }

    pub fn canonical_harness<'a>(&'a self, name: &'a str) -> &'a str {
        self.harness_aliases
            .get(name)
            .map(|alias| alias.target.as_str())
            .unwrap_or(name)
    }

    pub fn harness(&self, name: &str) -> Result<&Harness> {
        let canonical = self.canonical_harness(name);
        self.harnesses.get(canonical).ok_or_else(|| Error::UnknownHarness {
            name: name.to_string(),
            known: join_keys(&self.harnesses),
        })
    }

    pub fn resolve(&self, harness: &str, role: Option<&str>, extra_packs: &[String]) -> Result<Resolve> {
        let deprecated_harness = self.harness_aliases.get(harness).and_then(|alias| {
            if alias.deprecated {
                Some(harness.to_string())
            } else {
                None
            }
        });
        let harness = self.canonical_harness(harness);
        let h = self.harness(harness)?;
        if h.status != "active" {
            return Err(Error::NotInstallable(harness.to_string(), h.status.clone()));
        }

        let (used_role, selected, role_skills, may_spawn) = if extra_packs.is_empty() {
            let used = role
                .filter(|r| !r.is_empty())
                .map(str::to_string)
                .filter(|r| !r.is_empty())
                .or_else(|| {
                    if h.default_role.is_empty() {
                        None
                    } else {
                        Some(h.default_role.clone())
                    }
                })
                .ok_or_else(|| Error::RoleRequired(harness.to_string()))?;
            let spec = h.roles.get(&used).ok_or_else(|| Error::UnknownRole {
                role: used.clone(),
                harness: harness.to_string(),
                known: join_keys(&h.roles),
            })?;
            (
                used,
                spec.packages().to_vec(),
                spec.skills().to_vec(),
                spec.may_spawn().to_vec(),
            )
        } else {
            (
                role.unwrap_or("").to_string(),
                extra_packs.to_vec(),
                Vec::new(),
                Vec::new(),
            )
        };

        let unknown: Vec<_> = selected
            .iter()
            .filter(|p| !h.packages.contains_key(p.as_str()))
            .cloned()
            .collect();
        if !unknown.is_empty() {
            return Err(Error::UnknownPackages {
                harness: harness.to_string(),
                names: unknown.join(", "),
            });
        }

        let private: Vec<String> = selected
            .iter()
            .filter(|p| !h.packages[*p].student_safe)
            .cloned()
            .collect();
        let student_safe: Vec<String> = selected
            .iter()
            .filter(|p| h.packages[*p].student_safe)
            .cloned()
            .collect();
        let prune = h.prune.get(&used_role).cloned().unwrap_or_default();
        let (role_skills, mut deprecated_skills) = self.canonicalize_skills(&role_skills);
        let (always_skills, always_deprecated) = self.canonicalize_skills(&self.core.always_skills);
        for name in always_deprecated {
            if !deprecated_skills.iter().any(|existing| existing == &name) {
                deprecated_skills.push(name);
            }
        }
        let skills = merge_skill_names(&always_skills, &role_skills);

        Ok(Resolve {
            harness: harness.to_string(),
            deprecated_harness,
            role: used_role,
            packages: selected,
            skills,
            may_spawn,
            deprecated_skills,
            private,
            student_safe,
            workspace: h.workspace.clone(),
            prune,
            core_rules: self.core.rules.clone(),
            library_skills: self.library.skills.clone(),
        })
    }

    pub fn package_path(&self, harness: &str, pkg: &str) -> Result<PathBuf> {
        let h = self.harness(harness)?;
        let meta = h.packages.get(pkg).ok_or_else(|| Error::UnknownPackage {
            harness: harness.to_string(),
            package: pkg.to_string(),
        })?;
        Ok(PathBuf::from(&meta.path))
    }

    pub fn package_safe(&self, harness: &str, pkg: &str) -> Result<bool> {
        let h = self.harness(harness)?;
        let meta = h.packages.get(pkg).ok_or_else(|| Error::UnknownPackage {
            harness: harness.to_string(),
            package: pkg.to_string(),
        })?;
        Ok(meta.student_safe)
    }

    pub fn format_list(&self) -> String {
        let name = if self.kit.name.is_empty() {
            "symkit"
        } else {
            &self.kit.name
        };
        let adapters = self.adapters.default.join(" ");

        let mut meta: Vec<(&str, &str)> = vec![("KIT", name)];
        if !self.kit.description.is_empty() {
            meta.push(("DESC", &self.kit.description));
        }
        meta.push(("ADAPTERS_DEFAULT", &adapters));

        let mut rows: Vec<Vec<String>> = Vec::new();
        for (hname, h) in &self.harnesses {
            let role = if h.default_role.is_empty() {
                "-"
            } else {
                h.default_role.as_str()
            };
            rows.push(vec![
                hname.clone(),
                h.status.clone(),
                role.to_string(),
                h.description.clone(),
            ]);
        }

        let mut out = aligned_kv(&meta);
        out.push('\n');
        out.push_str(&aligned_table(
            &["HARNESS", "STATUS", "DEFAULT_ROLE", "DESCRIPTION"],
            &rows,
        ));
        let harness_aliases = self.format_harness_aliases(None);
        if !harness_aliases.is_empty() {
            out.push('\n');
            out.push_str(&harness_aliases);
        }
        let aliases = self.format_skill_aliases();
        if !aliases.is_empty() {
            out.push('\n');
            out.push_str(&aliases);
        }
        out
    }

    pub fn format_show(&self, name: &str) -> Result<String> {
        let canonical = self.canonical_harness(name);
        let h = self.harness(canonical)?;
        let mut out = String::new();
        out.push_str(&format!("HARNESS={canonical}\n"));
        if let Some(alias) = self.harness_aliases.get(name) {
            if alias.deprecated {
                out.push_str(&format!("NOTE=harness '{name}' is deprecated; use '{canonical}'\n"));
            }
        }
        out.push_str(&format!("STATUS={}\n", h.status));
        out.push_str(&format!("DESCRIPTION={}\n", h.description));
        out.push_str(&format!("DEFAULT_ROLE={}\n", h.default_role));
        out.push_str(&format!("WORKSPACE={}\n", h.workspace));
        if !h.templates.is_empty() {
            out.push_str("TEMPLATE\tDEST\tPATH\n");
            for (id, tmpl) in &h.templates {
                out.push_str(&format!("{id}\t{}\t{}\n", tmpl.dest_name(), tmpl.path));
            }
        }
        out.push_str("PACKAGE\tSAFE\tPATH\tDESCRIPTION\n");
        for (pkg, meta) in &h.packages {
            let safe = if meta.student_safe { "yes" } else { "no" };
            out.push_str(&format!("{pkg}\t{safe}\t{}\t{}\n", meta.path, meta.description));
        }
        out.push_str("ROLE\tPACKAGES\tSKILLS\tMAY_SPAWN\n");
        for (role, spec) in &h.roles {
            let skills = spec
                .skills()
                .iter()
                .map(|name| self.canonical_skill(name))
                .collect::<Vec<_>>()
                .join(" ");
            out.push_str(&format!(
                "{role}\t{}\t{skills}\t{}\n",
                spec.packages().join(" "),
                spec.may_spawn().join(" ")
            ));
        }
        let harness_aliases = self.format_harness_aliases(Some(canonical));
        if !harness_aliases.is_empty() {
            out.push('\n');
            out.push_str(&harness_aliases);
        }
        let aliases = self.format_skill_aliases();
        if !aliases.is_empty() {
            out.push('\n');
            out.push_str(&aliases);
        }
        Ok(out)
    }

    pub fn canonical_skill<'a>(&'a self, name: &'a str) -> &'a str {
        self.library
            .skill_aliases
            .get(name)
            .map(|alias| alias.target.as_str())
            .unwrap_or(name)
    }

    fn canonicalize_skills(&self, names: &[String]) -> (Vec<String>, Vec<String>) {
        let mut out = Vec::new();
        let mut deprecated = Vec::new();
        for name in names {
            let canonical = self.canonical_skill(name);
            if let Some(alias) = self.library.skill_aliases.get(name) {
                if alias.deprecated && !deprecated.iter().any(|existing| existing == name) {
                    deprecated.push(name.clone());
                }
            }
            if !canonical.is_empty() && !out.iter().any(|existing| existing == canonical) {
                out.push(canonical.to_string());
            }
        }
        (out, deprecated)
    }

    fn format_harness_aliases(&self, target: Option<&str>) -> String {
        let rows: Vec<Vec<String>> = self
            .harness_aliases
            .iter()
            .filter(|(_, alias)| match target {
                Some(name) => alias.target == name,
                None => true,
            })
            .map(|(name, alias)| {
                vec![
                    name.clone(),
                    alias.target.clone(),
                    if alias.deprecated { "yes" } else { "no" }.to_string(),
                ]
            })
            .collect();
        if rows.is_empty() {
            return String::new();
        }
        aligned_table(&["HARNESS_ALIAS", "TARGET", "DEPRECATED"], &rows)
    }

    fn format_skill_aliases(&self) -> String {
        if self.library.skill_aliases.is_empty() {
            return String::new();
        }
        let rows: Vec<Vec<String>> = self
            .library
            .skill_aliases
            .iter()
            .map(|(name, alias)| {
                vec![
                    name.clone(),
                    alias.target.clone(),
                    if alias.deprecated { "yes" } else { "no" }.to_string(),
                ]
            })
            .collect();
        aligned_table(&["SKILL_ALIAS", "TARGET", "DEPRECATED"], &rows)
    }

    /// Alias targets are real skill directories. Alias names are not.
    pub fn check_skill_aliases(&self, kit: &Path) -> Result<()> {
        for (name, alias) in &self.library.skill_aliases {
            if !valid_agent_stem(name) {
                return Err(Error::InvalidSkillAlias {
                    name: name.clone(),
                    reason: "name must be a bare skill stem".into(),
                });
            }
            if !valid_agent_stem(&alias.target) || self.library.skill_aliases.contains_key(&alias.target) {
                return Err(Error::InvalidSkillAlias {
                    name: name.clone(),
                    reason: format!("target '{}' must be a skill directory, not another alias", alias.target),
                });
            }
            let target = kit.join(self.skill_path(&alias.target));
            if !target.is_dir() {
                return Err(Error::UnknownSkill {
                    name: alias.target.clone(),
                    path: target,
                });
            }
            let alias_dir = kit.join(&self.library.skills).join(name);
            if alias_dir.is_dir() {
                return Err(Error::InvalidSkillAlias {
                    name: name.clone(),
                    reason: format!("alias name is also a skill directory ({})", alias_dir.display()),
                });
            }
        }
        Ok(())
    }

    /// Alias targets are harness ids. Alias names are not harness directories.
    pub fn check_harness_aliases(&self, kit: &Path) -> Result<()> {
        for (name, alias) in &self.harness_aliases {
            if !valid_agent_stem(name) {
                return Err(Error::InvalidHarnessAlias {
                    name: name.clone(),
                    reason: "name must be a bare harness id".into(),
                });
            }
            if !valid_agent_stem(&alias.target) || self.harness_aliases.contains_key(&alias.target) {
                return Err(Error::InvalidHarnessAlias {
                    name: name.clone(),
                    reason: format!("target '{}' must be a harness id, not another alias", alias.target),
                });
            }
            if !self.harnesses.contains_key(&alias.target) {
                return Err(Error::InvalidHarnessAlias {
                    name: name.clone(),
                    reason: format!("target '{}' is not a harness", alias.target),
                });
            }
            if self.harnesses.contains_key(name) {
                return Err(Error::InvalidHarnessAlias {
                    name: name.clone(),
                    reason: "alias name is also a harness id".into(),
                });
            }
            let shadow = kit.join("harnesses").join(name);
            if shadow.is_dir() {
                return Err(Error::InvalidHarnessAlias {
                    name: name.clone(),
                    reason: format!("alias name is also a harness directory ({})", shadow.display()),
                });
            }
        }
        Ok(())
    }

    /// Each `may_spawn` name is an agent file in a package that role installs.
    /// Any other role that does not install such a package must prune the name.
    pub fn check_spawn_agents(&self, kit: &Path) -> Result<()> {
        for (harness_name, harness) in &self.harnesses {
            for (role, spec) in &harness.roles {
                let spawn = spec.may_spawn();
                if spawn.is_empty() {
                    continue;
                }
                let mut seen = Vec::new();
                for name in spawn {
                    if !valid_agent_stem(name) || seen.iter().any(|s| s == name) {
                        return Err(Error::InvalidSpawnAgent {
                            harness: harness_name.clone(),
                            role: role.clone(),
                            name: name.clone(),
                        });
                    }
                    seen.push(name.clone());
                    let shippers = packages_shipping_agent(kit, harness, name);
                    if !spec.packages().iter().any(|pkg| shippers.iter().any(|s| s == pkg)) {
                        return Err(Error::UnknownSpawnAgent {
                            harness: harness_name.clone(),
                            role: role.clone(),
                            name: name.clone(),
                        });
                    }
                    if harness
                        .prune
                        .get(role)
                        .is_some_and(|prune| prune.agents.iter().any(|agent| agent == name))
                    {
                        return Err(Error::SpawnAgentPrunedByOwner {
                            harness: harness_name.clone(),
                            role: role.clone(),
                            name: name.clone(),
                        });
                    }
                    for (other, other_spec) in &harness.roles {
                        if other == role {
                            continue;
                        }
                        let installs = other_spec
                            .packages()
                            .iter()
                            .any(|pkg| shippers.iter().any(|s| s == pkg));
                        let prunes = harness
                            .prune
                            .get(other)
                            .is_some_and(|prune| prune.agents.iter().any(|agent| agent == name));
                        if !installs && !prunes {
                            return Err(Error::SpawnAgentNotPruned {
                                harness: harness_name.clone(),
                                role: other.clone(),
                                name: name.clone(),
                            });
                        }
                    }
                }
            }
        }
        Ok(())
    }

    pub fn skill_path(&self, name: &str) -> PathBuf {
        PathBuf::from(&self.library.skills).join(self.canonical_skill(name))
    }

    pub fn doc_template(&self, harness: &str, id: &str) -> Result<&DocTemplate> {
        let h = self.harness(harness)?;
        h.templates.get(id).ok_or_else(|| Error::UnknownDocTemplate {
            name: id.to_string(),
            harness: harness.to_string(),
            known: join_keys(&h.templates),
        })
    }
}

fn merge_skill_names(always: &[String], role: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for name in always.iter().chain(role.iter()) {
        if !name.is_empty() && !out.iter().any(|s| s == name) {
            out.push(name.clone());
        }
    }
    out
}

fn aligned_kv(rows: &[(&str, &str)]) -> String {
    let width = rows.iter().map(|(k, _)| k.len()).max().unwrap_or(0);
    let mut out = String::new();
    for (key, value) in rows {
        out.push_str(&format!("{key:<width$}  {value}\n"));
    }
    out
}

fn aligned_table(headers: &[&str], rows: &[Vec<String>]) -> String {
    let mut widths: Vec<usize> = headers.iter().map(|h| h.len()).collect();
    for row in rows {
        for (i, cell) in row.iter().enumerate() {
            if let Some(w) = widths.get_mut(i) {
                *w = (*w).max(cell.len());
            }
        }
    }
    let mut out = pad_cells(headers.iter().copied(), &widths);
    out.push('\n');
    for row in rows {
        out.push_str(&pad_cells(row.iter().map(String::as_str), &widths));
        out.push('\n');
    }
    out
}

fn pad_cells<'a>(cells: impl IntoIterator<Item = &'a str>, widths: &[usize]) -> String {
    let cells: Vec<&str> = cells.into_iter().collect();
    cells
        .iter()
        .enumerate()
        .map(|(i, cell)| {
            if i + 1 == cells.len() {
                (*cell).to_string()
            } else {
                format!("{:<width$}", cell, width = widths[i] + 2)
            }
        })
        .collect()
}

fn valid_agent_stem(name: &str) -> bool {
    !name.is_empty() && name != "." && name != ".." && !name.contains(['/', '\\', '.'])
}

fn packages_shipping_agent(kit: &Path, harness: &Harness, name: &str) -> Vec<String> {
    harness
        .packages
        .iter()
        .filter(|(_, meta)| {
            kit.join(&meta.path)
                .join(".agents")
                .join("agents")
                .join(format!("{name}.md"))
                .is_file()
        })
        .map(|(pkg, _)| pkg.clone())
        .collect()
}

fn policy_rel(kit: &Path, rel: &str) -> Result<PathBuf> {
    let path = Path::new(rel);
    if rel.is_empty() || path.is_absolute() {
        return Err(Error::PolicyPath(rel.to_string()));
    }
    for comp in path.components() {
        if !matches!(comp, Component::Normal(_)) {
            return Err(Error::PolicyPath(rel.to_string()));
        }
    }
    Ok(kit.join(path))
}

fn join_keys<V>(map: &BTreeMap<String, V>) -> String {
    if map.is_empty() {
        "(none)".into()
    } else {
        map.keys().cloned().collect::<Vec<_>>().join(", ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn load_repo() -> Catalog {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("catalog.yaml");
        Catalog::load(path).expect("repo catalog")
    }

    #[test]
    fn resolve_instructor() {
        let cat = load_repo();
        let r = cat.resolve("education", Some("instructor"), &[]).unwrap();
        assert_eq!(r.packages, ["shared", "staff", "instructor"]);
        assert_eq!(r.may_spawn, ["materials-author"]);
        assert_eq!(r.private, ["staff", "instructor"]);
        assert_eq!(r.student_safe, ["shared"]);
        assert_eq!(r.prune.agents, ["ta"]);
        let faculty = cat.resolve("education", Some("faculty"), &[]).unwrap();
        assert_eq!(faculty.may_spawn, ["materials-author"]);
        assert!(r.skills.contains(&"check-citations".into()));
        assert!(r.skills.contains(&"write-gherkin".into()));
        assert!(r.skills.contains(&"course-prep".into()));
        assert!(r.skills.contains(&"migrate-course".into()));
        assert!(r.skills.contains(&"delegate".into()));
        assert_eq!(r.library_skills, "core/library/skills");
        assert!(faculty.skills.contains(&"delegate".into()));
    }

    #[test]
    fn resolve_researcher_skills() {
        let cat = load_repo();
        let r = cat.resolve("research", Some("researcher"), &[]).unwrap();
        assert_eq!(r.packages, ["shared", "researcher"]);
        assert_eq!(r.may_spawn, ["reviewer"]);
        assert!(r.skills.contains(&"write-gherkin".into()));
        assert!(r.skills.contains(&"write-manuscript".into()));
        assert!(r.skills.contains(&"write-irb".into()));
        assert!(r.skills.contains(&"review-manuscript".into()));
        assert!(r.skills.contains(&"delegate".into()));
        assert!(r.skills.contains(&"reproducibility-check".into()));
        assert!(!r.skills.iter().any(|skill| skill == "repro-check"));
        assert!(r.deprecated_skills.is_empty());
        assert!(!r.skills.contains(&"course-prep".into()));
        let materials = cat.resolve("research", Some("materials"), &[]).unwrap();
        assert_eq!(materials.packages, ["shared"]);
        assert!(materials.may_spawn.is_empty());
        assert!(!materials.skills.contains(&"delegate".into()));
        assert!(!materials.skills.contains(&"write-irb".into()));
        assert_eq!(materials.prune.agents, ["researcher", "reviewer"]);
    }

    #[test]
    fn repro_check_alias_installs_canonical_skill() {
        let cat = load_repo();
        assert!(
            cat.skill_path("repro-check")
                .ends_with("core/library/skills/reproducibility-check")
        );
        cat.check_skill_aliases(Path::new(env!("CARGO_MANIFEST_DIR"))).unwrap();
        let listed = cat.format_list();
        assert!(listed.contains("SKILL_ALIAS"));
        assert!(listed.contains("repro-check"));
        assert!(listed.contains("reproducibility-check"));

        let yaml = r#"
version: 1
library:
  skills: skills
  skill_aliases:
    repro-check:
      target: reproducibility-check
      deprecated: true
harnesses:
  demo:
    status: active
    default_role: lead
    packages:
      shared:
        path: pkg
        student_safe: true
    roles:
      lead:
        packages: [shared]
        skills: [repro-check, reproducibility-check]
"#;
        let cat: Catalog = serde_yaml::from_str(yaml).unwrap();
        let resolved = cat.resolve("demo", Some("lead"), &[]).unwrap();
        assert_eq!(resolved.skills, ["reproducibility-check"]);
        assert_eq!(resolved.deprecated_skills, ["repro-check"]);
    }

    #[test]
    fn skill_alias_refuses_missing_target_and_shadow_directory() {
        let dir = tempfile::tempdir().unwrap();
        let kit = dir.path();
        let yaml = r#"
version: 1
library:
  skills: skills
  skill_aliases:
    repro-check:
      target: reproducibility-check
      deprecated: true
harnesses: {}
"#;
        let cat: Catalog = serde_yaml::from_str(yaml).unwrap();
        let missing = cat.check_skill_aliases(kit).unwrap_err();
        assert!(missing.to_string().contains("reproducibility-check"), "{missing}");

        fs::create_dir_all(kit.join("skills/reproducibility-check")).unwrap();
        cat.check_skill_aliases(kit).unwrap();
        fs::create_dir_all(kit.join("skills/repro-check")).unwrap();
        let shadow = cat.check_skill_aliases(kit).unwrap_err();
        assert!(shadow.to_string().contains("repro-check"), "{shadow}");
    }

    #[test]
    fn resolve_learner_omits_staff_skills() {
        let cat = load_repo();
        let r = cat.resolve("education", Some("learner"), &[]).unwrap();
        assert!(r.skills.contains(&"lab-tutor".into()));
        assert!(!r.skills.contains(&"delegate".into()));
        assert!(!r.skills.contains(&"write-gherkin".into()));
        assert!(!r.skills.contains(&"evaluate-content".into()));
        assert!(!r.skills.contains(&"migrate-course".into()));
    }

    #[test]
    fn canonical_agents_overlay() {
        let cat = load_repo();
        assert_eq!(cat.canonical.agents_md(), "AGENTS.md");
        assert_eq!(cat.canonical.agents_overlay(), "AGENTS-SYMKIT.md");
    }

    #[test]
    fn resolve_default_role() {
        let cat = load_repo();
        let r = cat.resolve("education", None, &[]).unwrap();
        assert_eq!(r.role, "instructor");
    }

    #[test]
    fn resolve_later_refused() {
        let cat: Catalog = serde_yaml::from_str(
            "version: 1\nharnesses:\n  stub:\n    status: later\n    packages: {}\n    roles: {}\n",
        )
        .unwrap();
        let err = cat.resolve("stub", None, &[]).unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("not installable"), "{msg}");
    }

    #[test]
    fn resolve_performance_coach() {
        let cat = load_repo();
        let r = cat.resolve("performance", Some("coach"), &[]).unwrap();
        assert_eq!(r.packages, ["shared", "coach"]);
        assert_eq!(r.may_spawn, ["analyst"]);
        assert!(r.skills.contains(&"session-plan".into()));
        assert!(r.skills.contains(&"delegate".into()));
        assert!(r.skills.contains(&"movement-review".into()));
        assert!(r.skills.contains(&"physio-explain".into()));
        assert!(!r.skills.contains(&"course-prep".into()));
        let alias = cat.resolve("performance", Some("performance-coach"), &[]).unwrap();
        assert_eq!(alias.may_spawn, ["analyst"]);
        assert!(alias.skills.contains(&"delegate".into()));
        let materials = cat.resolve("performance", Some("materials"), &[]).unwrap();
        assert!(materials.may_spawn.is_empty());
        assert_eq!(materials.prune.agents, ["coach", "analyst"]);
        let packs = cat.resolve("performance", None, &["shared".into()]).unwrap();
        assert!(packs.may_spawn.is_empty());
    }

    #[test]
    fn repo_spawn_agents_match_packages_and_prune() {
        let cat = load_repo();
        cat.check_spawn_agents(Path::new(env!("CARGO_MANIFEST_DIR"))).unwrap();
        let shown = cat.format_show("performance").unwrap();
        assert!(shown.contains("ROLE\tPACKAGES\tSKILLS\tMAY_SPAWN"));
        assert!(
            shown
                .lines()
                .any(|line| line.starts_with("coach\t") && line.ends_with("\tanalyst"))
        );
    }

    #[test]
    fn spawn_refuses_missing_file_missing_prune_and_owner_prune() {
        let dir = tempfile::tempdir().unwrap();
        let kit = dir.path();
        let agent_dir = kit.join("pkg/lead/.agents/agents");
        fs::create_dir_all(&agent_dir).unwrap();
        fs::write(agent_dir.join("helper.md"), "# helper\n").unwrap();
        fs::create_dir_all(kit.join("pkg/shared")).unwrap();

        let missing_prune = demo_catalog(false, false, "[helper]");
        let err = missing_prune.check_spawn_agents(kit).unwrap_err();
        assert!(err.to_string().contains("materials"), "{err}");

        let ok = demo_catalog(false, true, "[helper]");
        ok.check_spawn_agents(kit).unwrap();

        let missing_file = demo_catalog(false, true, "[nope]");
        let err = missing_file.check_spawn_agents(kit).unwrap_err();
        assert!(err.to_string().contains("nope"), "{err}");

        let owner_prunes = demo_catalog(true, true, "[helper]");
        let err = owner_prunes.check_spawn_agents(kit).unwrap_err();
        assert!(err.to_string().contains("prunes"), "{err}");

        let bad_name = demo_catalog(false, true, "[helper.md]");
        let err = bad_name.check_spawn_agents(kit).unwrap_err();
        assert!(err.to_string().contains("invalid"), "{err}");
    }

    fn demo_catalog(lead_prunes: bool, materials_prunes: bool, may_spawn: &str) -> Catalog {
        let lead_prune = if lead_prunes { "{ agents: [helper] }" } else { "{}" };
        let materials_prune = if materials_prunes { "{ agents: [helper] }" } else { "{}" };
        let yaml = format!(
            r#"
version: 1
harnesses:
  demo:
    status: active
    packages:
      lead:
        path: pkg/lead
        student_safe: true
      shared:
        path: pkg/shared
        student_safe: true
    roles:
      lead:
        packages: [lead]
        may_spawn: {may_spawn}
      materials:
        packages: [shared]
    prune:
      lead: {lead_prune}
      materials: {materials_prune}
"#
        );
        serde_yaml::from_str(&yaml).unwrap()
    }

    #[test]
    fn resolve_unknown_role() {
        let cat = load_repo();
        let err = cat.resolve("education", Some("dean"), &[]).unwrap_err();
        assert!(err.to_string().contains("unknown role"));
    }

    #[test]
    fn resolve_explicit_packs() {
        let cat = load_repo();
        let r = cat
            .resolve("education", None, &["shared".into(), "learner".into()])
            .unwrap();
        assert_eq!(r.packages, ["shared", "learner"]);
        assert!(r.role.is_empty());
        assert_eq!(r.skills, ["check-citations"]);
    }

    #[test]
    fn list_has_header() {
        let cat = load_repo();
        let s = cat.format_list();
        assert!(s.lines().any(|l| l.starts_with("HARNESS")));
        assert!(s.contains("education"));
        assert!(s.contains("product"));
        assert!(s.contains("creative"));
        assert!(s.contains("performance"));
        assert!(s.contains("engineering"));
    }

    #[test]
    fn resolve_product_pm_alias() {
        let cat = load_repo();
        let r = cat.resolve("product", Some("pm"), &[]).unwrap();
        assert_eq!(r.packages, ["shared", "product-manager"]);
        assert!(r.skills.contains(&"write-prd".into()));
        assert!(r.skills.contains(&"write-gherkin".into()));
        assert!(!r.skills.contains(&"naming".into()));
        assert!(!r.private.iter().any(|p| p == "product-manager"));
    }

    #[test]
    fn resolve_creative_director() {
        let cat = load_repo();
        let r = cat.resolve("creative", Some("creative"), &[]).unwrap();
        assert_eq!(r.packages, ["shared", "creative-director"]);
        assert_eq!(r.may_spawn, ["copywriter", "editor"]);
        assert!(r.skills.contains(&"naming".into()));
        assert!(r.skills.contains(&"delegate".into()));
        assert!(!r.skills.iter().any(|s| s == "write-prd"));
        let director = cat.resolve("creative", Some("creative-director"), &[]).unwrap();
        assert_eq!(director.may_spawn, ["copywriter", "editor"]);
        assert!(director.skills.contains(&"delegate".into()));
    }

    #[test]
    fn resolve_creative_materials_prunes_specialists() {
        let cat = load_repo();
        let r = cat.resolve("creative", Some("materials"), &[]).unwrap();
        assert_eq!(r.packages, ["shared"]);
        assert_eq!(r.prune.agents, ["creative-director", "copywriter", "editor"]);
    }

    #[test]
    fn resolve_engineer() {
        let cat = load_repo();
        let r = cat.resolve("engineering", Some("swe"), &[]).unwrap();
        assert_eq!(r.packages, ["shared", "engineer"]);
        assert!(r.skills.contains(&"write-tests".into()));
        assert!(r.skills.contains(&"write-docs".into()));
        assert!(r.skills.contains(&"write-gherkin".into()));
        assert!(r.skills.contains(&"pre-merge-check".into()));
        assert!(r.skills.contains(&"release-review".into()));
        assert!(!r.skills.contains(&"write-prd".into()));
        let engineer = cat.resolve("engineering", Some("engineer"), &[]).unwrap();
        assert!(engineer.skills.contains(&"pre-merge-check".into()));
        assert!(engineer.skills.contains(&"release-review".into()));
        let materials = cat.resolve("engineering", Some("materials"), &[]).unwrap();
        assert!(!materials.skills.contains(&"pre-merge-check".into()));
        assert!(!materials.skills.contains(&"release-review".into()));
    }

    #[test]
    fn resolve_finance_peers_spawn_leaves() {
        let cat = load_repo();
        let advisor = cat.resolve("finance", Some("financial-advisor"), &[]).unwrap();
        assert_eq!(advisor.packages, ["shared", "financial-advisor", "cpa", "specialists"]);
        assert_eq!(advisor.may_spawn, ["bookkeeper", "file-reviewer"]);
        assert!(advisor.skills.contains(&"delegate".into()));
        assert!(advisor.skills.contains(&"check-citations".into()));
        let alias = cat.resolve("finance", Some("fa"), &[]).unwrap();
        assert_eq!(alias.may_spawn, advisor.may_spawn);
        let cpa = cat.resolve("finance", Some("cpa"), &[]).unwrap();
        assert_eq!(cpa.packages, advisor.packages);
        assert_eq!(cpa.may_spawn, advisor.may_spawn);
        let materials = cat.resolve("finance", Some("materials"), &[]).unwrap();
        assert_eq!(materials.packages, ["shared"]);
        assert!(materials.may_spawn.is_empty());
        assert!(!materials.skills.contains(&"delegate".into()));
        assert_eq!(
            materials.prune.agents,
            ["financial-advisor", "cpa", "bookkeeper", "file-reviewer"]
        );
    }

    #[test]
    fn resolve_legal_lawyer_and_paralegal() {
        let cat = load_repo();
        let lawyer = cat.resolve("legal", Some("lawyer"), &[]).unwrap();
        assert_eq!(lawyer.packages, ["shared", "lawyer", "paralegal", "clerk"]);
        assert_eq!(lawyer.may_spawn, ["paralegal", "law-clerk"]);
        assert!(lawyer.skills.contains(&"matter-brief".into()));
        assert!(lawyer.skills.contains(&"matter-draft".into()));
        assert!(lawyer.skills.contains(&"authority-check".into()));
        assert!(lawyer.skills.contains(&"record-index".into()));
        assert!(lawyer.skills.contains(&"delegate".into()));
        let paralegal = cat.resolve("legal", Some("paralegal"), &[]).unwrap();
        assert_eq!(paralegal.packages, ["shared", "paralegal", "clerk"]);
        assert_eq!(paralegal.may_spawn, ["law-clerk"]);
        assert!(!paralegal.skills.contains(&"matter-brief".into()));
        assert!(paralegal.skills.contains(&"matter-draft".into()));
        assert_eq!(paralegal.prune.agents, ["lawyer"]);
        let materials = cat.resolve("legal", Some("materials"), &[]).unwrap();
        assert_eq!(materials.packages, ["shared"]);
        assert!(materials.may_spawn.is_empty());
        assert!(!materials.skills.contains(&"delegate".into()));
        assert_eq!(materials.prune.agents, ["lawyer", "paralegal", "law-clerk"]);
        assert!(cat.resolve("legal", Some("law-clerk"), &[]).is_err());
        assert!(cat.format_list().contains("legal"));
        cat.check_spawn_agents(Path::new(env!("CARGO_MANIFEST_DIR"))).unwrap();
    }

    #[test]
    fn resolve_comedy_spawns_dadbot() {
        let cat = load_repo();
        let comedian = cat.resolve("comedy", Some("comedian"), &[]).unwrap();
        assert_eq!(comedian.packages, ["shared", "comedian"]);
        assert_eq!(comedian.may_spawn, ["dadbot"]);
        assert!(comedian.skills.contains(&"write-bit".into()));
        assert!(comedian.skills.contains(&"punch-up".into()));
        assert!(comedian.skills.contains(&"dad-joke".into()));
        assert!(comedian.skills.contains(&"delegate".into()));
        let materials = cat.resolve("comedy", Some("materials"), &[]).unwrap();
        assert_eq!(materials.packages, ["shared"]);
        assert!(materials.may_spawn.is_empty());
        assert!(!materials.skills.contains(&"dad-joke".into()));
        assert_eq!(materials.prune.agents, ["comedian", "dadbot"]);
        assert!(cat.resolve("comedy", Some("dadbot"), &[]).is_err());
        assert!(cat.format_list().contains("comedy"));
    }

    #[test]
    fn resolve_characters_and_household_keep_one_voice() {
        let cat = load_repo();
        let santa = cat.resolve("characters", Some("santa"), &[]).unwrap();
        assert_eq!(santa.packages, ["shared", "santa"]);
        assert!(santa.may_spawn.is_empty());
        assert_eq!(santa.skills, ["check-citations"]);
        assert_eq!(
            santa.prune.agents,
            ["head-elf", "easter-bunny", "tooth-fairy", "norad-command-center"]
        );
        let tracker = cat.resolve("characters", Some("norad-command-center"), &[]).unwrap();
        assert_eq!(tracker.packages, ["shared", "norad-command-center"]);
        assert_eq!(
            tracker.prune.agents,
            ["santa", "head-elf", "easter-bunny", "tooth-fairy"]
        );
        let materials = cat.resolve("characters", Some("materials"), &[]).unwrap();
        assert_eq!(materials.packages, ["shared"]);
        assert_eq!(
            materials.prune.agents,
            [
                "santa",
                "head-elf",
                "easter-bunny",
                "tooth-fairy",
                "norad-command-center"
            ]
        );
        let story = cat.resolve("household", Some("storyteller"), &[]).unwrap();
        assert_eq!(story.packages, ["shared", "storyteller"]);
        assert_eq!(story.prune.agents, ["au-pair", "mr-fix-it"]);
        assert!(cat.resolve("characters", Some("tooth-faiy"), &[]).is_err());
        assert!(cat.format_list().contains("characters"));
        assert!(cat.format_list().contains("household"));
        cat.check_spawn_agents(Path::new(env!("CARGO_MANIFEST_DIR"))).unwrap();
    }

    #[test]
    fn teaching_alias_resolves_to_education() {
        let cat = load_repo();
        cat.check_harness_aliases(Path::new(env!("CARGO_MANIFEST_DIR")))
            .unwrap();
        let via_alias = cat.resolve("teaching", Some("learner"), &[]).unwrap();
        let via_name = cat.resolve("education", Some("learner"), &[]).unwrap();
        assert_eq!(via_alias.harness, "education");
        assert_eq!(via_name.harness, "education");
        assert_eq!(via_alias.packages, via_name.packages);
        assert_eq!(via_alias.skills, via_name.skills);
        assert_eq!(via_alias.deprecated_harness.as_deref(), Some("teaching"));
        assert!(via_name.deprecated_harness.is_none());
        let listed = cat.format_list();
        assert!(listed.contains("HARNESS_ALIAS"));
        assert!(listed.contains("teaching"));
        let shown = cat.format_show("teaching").unwrap();
        assert!(shown.lines().any(|line| line == "HARNESS=education"));
        assert!(shown.contains("deprecated"));
        assert!(shown.contains("HARNESS_ALIAS"));
    }

    #[test]
    fn harness_alias_refuses_missing_target_and_shadow_directory() {
        let dir = tempfile::tempdir().unwrap();
        let kit = dir.path();
        let missing: Catalog = serde_yaml::from_str(
            "version: 1\nharness_aliases:\n  teaching:\n    target: education\n    deprecated: true\nharnesses: {}\n",
        )
        .unwrap();
        let err = missing.check_harness_aliases(kit).unwrap_err();
        assert!(err.to_string().contains("education"), "{err}");

        let ok: Catalog = serde_yaml::from_str(
            "version: 1\nharness_aliases:\n  teaching:\n    target: education\n    deprecated: true\nharnesses:\n  education:\n    status: active\n    packages: {}\n    roles: {}\n",
        )
        .unwrap();
        ok.check_harness_aliases(kit).unwrap();
        fs::create_dir_all(kit.join("harnesses/teaching")).unwrap();
        let shadow = ok.check_harness_aliases(kit).unwrap_err();
        assert!(shadow.to_string().contains("teaching"), "{shadow}");
    }

    #[test]
    fn show_education_roles() {
        let cat = load_repo();
        let s = cat.format_show("education").unwrap();
        assert!(s.lines().any(|l| l.starts_with("instructor\t")));
    }

    #[test]
    fn show_lists_doc_templates() {
        let cat = load_repo();
        let education = cat.format_show("education").unwrap();
        assert!(education.contains("TEMPLATE\tDEST\tPATH"));
        assert!(education.lines().any(|l| l.starts_with("slos\t")));
        let research = cat.format_show("research").unwrap();
        assert!(research.lines().any(|l| l.starts_with("aims\t")));
        assert!(research.lines().any(|l| l.starts_with("protocol\t")));
        let product = cat.format_show("product").unwrap();
        assert!(!product.contains("TEMPLATE\t"));
    }

    #[test]
    fn doc_template_lookup() {
        let cat = load_repo();
        let slos = cat.doc_template("education", "slos").unwrap();
        assert_eq!(slos.dest_name(), "slos.md");
        let err = cat.doc_template("education", "aims").unwrap_err();
        assert!(err.to_string().contains("unknown doc template"));
    }

    #[test]
    fn coursework_and_exam_select_presets() {
        let cat = load_repo();
        let lab = cat.policy_selection("coursework", "learner").unwrap();
        assert_eq!(lab.network, "policies/network/network-true.yml");
        assert_eq!(lab.filesystem, "policies/filesystem/filesystem-true.yml");
        assert_eq!(lab.mcp, "policies/mcp/mcp-false.cedar");
        assert_eq!(
            lab.overlay,
            [
                "policies/network/network.tmp.yml",
                "policies/filesystem/filesystem.tmp.yml"
            ]
        );
        let exam = cat.policy_selection("exam", "learner").unwrap();
        assert_eq!(exam.network, "policies/network/network-false.yml");
        assert_eq!(exam.filesystem, "policies/filesystem/filesystem-false.yml");
        assert_eq!(exam.mcp, "policies/mcp/mcp-false.cedar");
        assert!(exam.overlay.is_empty());
        let staff = cat.policy_selection("exam", "instructor").unwrap();
        assert_eq!(staff, exam);
    }

    #[test]
    fn policy_use_case_rejects_unknown_preset_missing_file_and_escape() {
        let dir = std::env::temp_dir().join(format!("symkit-policy-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("policies/network")).unwrap();
        fs::write(dir.join("policies/network/network-false.yml"), "id: network-false\n").unwrap();

        let unknown = policy_catalog(
            &dir,
            r#"
presets:
  network-false:
    surface: network
    path: policies/network/network-false.yml
use_cases:
  exam:
    learner:
      network: missing
      filesystem: network-false
      mcp: network-false
    instructor:
      network: network-false
      filesystem: network-false
      mcp: network-false
"#,
        );
        let err = unknown.check_policies(&dir).unwrap_err();
        assert!(err.to_string().contains("unknown policy preset"));

        let missing = policy_catalog(
            &dir,
            r#"
presets:
  network-false:
    surface: network
    path: policies/network/absent.yml
"#,
        );
        let err = missing.check_policies(&dir).unwrap_err();
        assert!(err.to_string().contains("policy file missing"));

        let escape = policy_catalog(
            &dir,
            r#"
presets:
  network-false:
    surface: network
    path: ../network-false.yml
"#,
        );
        let err = escape.check_policies(&dir).unwrap_err();
        assert!(err.to_string().contains("must stay inside the kit"));
        let _ = fs::remove_dir_all(&dir);
    }

    fn policy_catalog(_kit: &Path, body: &str) -> Catalog {
        // The fixture is written at column 0. Nest it under `policies:`.
        let nested: String = body
            .lines()
            .filter(|line| !line.is_empty())
            .map(|line| format!("  {line}"))
            .collect::<Vec<_>>()
            .join("\n");
        let yaml = format!("version: 4\npolicies:\n{nested}\n");
        let cat: Catalog = serde_yaml::from_str(&yaml).unwrap();
        assert!(
            !cat.policies.presets.is_empty(),
            "test yaml did not nest under policies:\n{yaml}"
        );
        cat
    }
}
