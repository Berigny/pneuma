//! The dependency rules of foundation section 3.2, read from `cargo
//! metadata` (`docs/contracts/scan.md`, section 9).

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use crate::{finding, Finding, ScanError};

/// The two direct uses of SQLite the rules allow: a normal dependency of
/// the store, which owns the SQLite file, and a dev-dependency of one other
/// crate, each at one exact version, with one feature.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sqlite {
    /// The SQLite crate.
    pub name: &'static str,
    /// The crate that owns the SQLite file and may name it, as a normal
    /// dependency only.
    pub owner: &'static str,
    /// The crate that may name it, as a dev-dependency only.
    pub user: &'static str,
    /// The version requirement it must be named with.
    pub req: &'static str,
    /// The feature it must be named with.
    pub feature: &'static str,
}

/// The dependency rules, by crate name. Crates the rules name that the
/// workspace does not hold yet are simply absent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DepPolicy {
    /// The evidence store's crates (design section 1).
    pub store: &'static [&'static str],
    /// Crates whose tree holds none of the evidence store's crates.
    pub store_free: &'static [&'static str],
    /// The similarity crate.
    pub similar: &'static str,
    /// Crates that decide, count or place: none has the similarity crate in
    /// its tree.
    pub deciders: &'static [&'static str],
    /// Crates nothing depends on, not even as a dev-dependency.
    pub leaves: &'static [&'static str],
    /// Crates no workspace crate names as a dependency of any kind.
    pub banned: &'static [&'static str],
    /// The SQLite crate, which only its one allowed use may name.
    pub sqlite: Sqlite,
    /// The pure crates (foundation 1.2 and 3.1).
    pub pure: &'static [&'static str],
    /// Crates no pure crate's normal tree holds: foundation 3.2's four,
    /// those CER's own purity step refused, the banned crates, and the
    /// system keychain's.
    pub impure: &'static [&'static str],
    /// Crates whose roots need not deny the float lint: every other
    /// crate's do (foundation 3.2).
    pub floats: &'static [&'static str],
    /// The licence every workspace crate declares, compared as written:
    /// the owner's choice (foundation 4.1; `docs/decisions.md`,
    /// 2026-12-07). Empty, no crate's licence is checked.
    pub licence: &'static str,
}

impl DepPolicy {
    /// The rules of foundation section 3.2, as this repository keeps them.
    pub const REPOSITORY: DepPolicy = DepPolicy {
        store: &[
            "pneuma-evidence",
            "pneuma-coordinate",
            "pneuma-log",
            "pneuma-store",
        ],
        store_free: &["pneuma-rules"],
        similar: "pneuma-similar",
        deciders: &[
            "pneuma-rules",
            "pneuma-decide",
            "pneuma-grade",
            "pneuma-state",
            "pneuma-place",
            "pneuma-capture",
            "pneuma-profile",
        ],
        leaves: &["pneuma-synth"],
        banned: &["tokio", "rmcp", "reqwest", "hyper"],
        sqlite: Sqlite {
            name: "rusqlite",
            owner: "pneuma-store",
            user: "pneuma-synth",
            req: "=0.43",
            feature: "bundled",
        },
        pure: &[
            "pneuma-lattice",
            "pneuma-walks",
            "pneuma-codes",
            "pneuma-depth",
            "pneuma-rules",
            "pneuma-profile",
            "pneuma-grade",
            "pneuma-match",
            "pneuma-place",
            "pneuma-decide",
            "pneuma-state",
            "pneuma-screen",
            "pneuma-similar",
        ],
        impure: &[
            "rusqlite",
            "libsqlite3-sys",
            "pneuma-store",
            "getrandom",
            "tokio",
            "rmcp",
            "reqwest",
            "hyper",
            "axum",
            "security-framework",
        ],
        floats: &["pneuma-synth"],
        licence: "Apache-2.0",
    };
}

/// A dependency's kind, as Cargo names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Kind {
    Normal,
    Build,
    Dev,
}

impl Kind {
    fn read(kind: &Value) -> Option<Kind> {
        match kind {
            Value::Null => Some(Kind::Normal),
            Value::String(s) if s == "build" => Some(Kind::Build),
            Value::String(s) if s == "dev" => Some(Kind::Dev),
            _ => None,
        }
    }

    /// How a finding names a dependency of this kind.
    fn noun(self) -> &'static str {
        match self {
            Kind::Normal => "dependency",
            Kind::Build => "build-dependency",
            Kind::Dev => "dev-dependency",
        }
    }
}

/// A dependency a workspace crate's manifest names.
struct Declared<'m> {
    name: &'m str,
    kind: Kind,
    req: &'m str,
    features: Vec<&'m str>,
}

/// A workspace crate: id, name, manifest path, licence expression (none
/// without a licence field) and declared dependencies.
type Member<'m> = (&'m str, &'m str, String, Option<&'m str>, Vec<Declared<'m>>);

/// The parts of `cargo metadata` the rules read.
struct Graph<'m> {
    /// Package names by id.
    names: BTreeMap<&'m str, &'m str>,
    /// Workspace crates: id, name, manifest path, licence expression and
    /// declared dependencies.
    members: Vec<Member<'m>>,
    /// The resolved dependencies by id: each dependency's id and kinds.
    resolved: BTreeMap<&'m str, Vec<(&'m str, BTreeSet<Kind>)>>,
}

fn bad() -> ScanError {
    ScanError::Cargo {
        command: "metadata",
    }
}

fn text(value: &Value) -> Result<&str, ScanError> {
    value.as_str().ok_or_else(bad)
}

fn list(value: &Value) -> Result<&Vec<Value>, ScanError> {
    value.as_array().ok_or_else(bad)
}

impl<'m> Graph<'m> {
    fn read(metadata: &'m Value) -> Result<Graph<'m>, ScanError> {
        let root = text(&metadata["workspace_root"])?;
        let members: BTreeSet<&str> = list(&metadata["workspace_members"])?
            .iter()
            .map(text)
            .collect::<Result<_, _>>()?;
        let mut names = BTreeMap::new();
        let mut workspace = Vec::new();
        for package in list(&metadata["packages"])? {
            let id = text(&package["id"])?;
            let name = text(&package["name"])?;
            names.insert(id, name);
            if !members.contains(id) {
                continue;
            }
            let manifest = text(&package["manifest_path"])?;
            // Cargo reports native paths. Findings use repository-relative slashes.
            #[cfg(windows)]
            let (root, manifest) = (
                &root.replace('\\', "/")[..],
                &manifest.replace('\\', "/")[..],
            );
            let manifest = manifest
                .strip_prefix(root)
                .and_then(|m| m.strip_prefix('/'))
                .unwrap_or(manifest)
                .to_owned();
            let licence = match &package["license"] {
                Value::Null => None,
                other => Some(text(other)?),
            };
            let mut declared = Vec::new();
            for dep in list(&package["dependencies"])? {
                declared.push(Declared {
                    name: text(&dep["name"])?,
                    kind: Kind::read(&dep["kind"]).ok_or_else(bad)?,
                    req: text(&dep["req"])?,
                    features: list(&dep["features"])?
                        .iter()
                        .map(text)
                        .collect::<Result<_, _>>()?,
                });
            }
            workspace.push((id, name, manifest, licence, declared));
        }
        let mut resolved = BTreeMap::new();
        for node in list(&metadata["resolve"]["nodes"])? {
            let mut out = Vec::new();
            for dep in list(&node["deps"])? {
                let kinds = list(&dep["dep_kinds"])?
                    .iter()
                    .map(|k| Kind::read(&k["kind"]).ok_or_else(bad))
                    .collect::<Result<_, _>>()?;
                out.push((text(&dep["pkg"])?, kinds));
            }
            resolved.insert(text(&node["id"])?, out);
        }
        Ok(Graph {
            names,
            members: workspace,
            resolved,
        })
    }

    /// The names of the packages reachable from `start`: over dependencies of a
    /// kind in `first` from `start` itself, then over dependencies of a kind in
    /// `then`.
    fn reach(&self, start: &'m str, first: &[Kind], then: &[Kind]) -> BTreeSet<&'m str> {
        let mut seen: BTreeSet<&str> = BTreeSet::new();
        let mut todo = vec![(start, first)];
        while let Some((id, kinds)) = todo.pop() {
            for (dep, dep_kinds) in self.resolved.get(id).into_iter().flatten() {
                if kinds.iter().any(|k| dep_kinds.contains(k)) && seen.insert(dep) {
                    todo.push((dep, then));
                }
            }
        }
        seen.iter()
            .filter_map(|id| self.names.get(id).copied())
            .collect()
    }
}

const ALL: [Kind; 3] = [Kind::Normal, Kind::Build, Kind::Dev];
const BUILT: [Kind; 2] = [Kind::Normal, Kind::Build];
const NORMAL: [Kind; 1] = [Kind::Normal];

/// The findings of the dependency rules over `metadata`, the output of
/// `cargo metadata --format-version 1`: each at the manifest of the crate
/// that breaks a rule, at line 0, sorted. Metadata without its dependency
/// graph is an error.
pub fn deps(metadata: &Value, policy: &DepPolicy) -> Result<Vec<Finding>, ScanError> {
    let graph = Graph::read(metadata)?;
    let mut out = Vec::new();
    for (id, name, manifest, licence, declared) in &graph.members {
        let at = |what: String| finding(manifest, 0, &what);
        if !policy.licence.is_empty() && *licence != Some(policy.licence) {
            out.push(at(match licence {
                Some(other) => format!("licence {other}, not {}", policy.licence),
                None => format!("no licence, not {}", policy.licence),
            }));
        }
        // A crate's tree: its own dependencies of every kind, then theirs
        // that are built with them.
        let tree = graph.reach(id, &ALL, &BUILT);
        if policy.store_free.contains(name) {
            for dep in tree.iter().filter(|d| policy.store.contains(d)) {
                out.push(at(format!("{dep} in its tree")));
            }
        }
        if policy.deciders.contains(name) && tree.contains(policy.similar) {
            out.push(at(format!("{} in its tree", policy.similar)));
        }
        if policy.pure.contains(name) {
            let normal = graph.reach(id, &NORMAL, &NORMAL);
            for dep in normal.iter().filter(|d| policy.impure.contains(d)) {
                out.push(at(format!("{dep} in its normal tree")));
            }
        }
        for dep in declared {
            if policy.leaves.contains(&dep.name) || policy.banned.contains(&dep.name) {
                out.push(at(format!("{} as a {}", dep.name, dep.kind.noun())));
            }
            let sqlite = &policy.sqlite;
            if dep.name != sqlite.name {
                continue;
            }
            let owned = *name == sqlite.owner && dep.kind == Kind::Normal;
            let tested = *name == sqlite.user && dep.kind == Kind::Dev;
            if !owned && !tested {
                out.push(at(format!("{} as a {}", dep.name, dep.kind.noun())));
                continue;
            }
            if dep.req != sqlite.req {
                out.push(at(format!(
                    "{} at {}, not {}",
                    dep.name, dep.req, sqlite.req
                )));
            }
            if !dep.features.contains(&sqlite.feature) {
                out.push(at(format!("{} without {}", dep.name, sqlite.feature)));
            }
        }
    }
    out.sort();
    out.dedup();
    Ok(out)
}
