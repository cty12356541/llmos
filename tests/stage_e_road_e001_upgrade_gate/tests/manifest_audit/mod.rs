//! ADR-0027 §2.4. Audit delivered packages independently of the test host.
//! The offline declaration walk expands aliases, inherited dependencies and
//! target tables even with a cold cache. Also check the locked, all-target
//! resolution because a registry declaration may resolve to a local patch.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use nlos_certify::json::{JsonValue, parse_json};
use stage_e_road_e001_upgrade_gate::{FROZEN_N1_SAMPLES, SampleKind, TempHostWorkspace};

fn metadata(manifest: &Path, options: &[&str]) -> JsonValue {
    let output = Command::new(env!("CARGO"))
        .current_dir(manifest.parent().unwrap())
        .args(["metadata", "--format-version", "1", "--locked"])
        .args(options)
        .arg("--manifest-path")
        .arg(manifest)
        .output()
        .expect("run Cargo metadata");
    assert!(
        output.status.success(),
        "metadata for {} failed: {}",
        manifest.display(),
        String::from_utf8_lossy(&output.stderr)
    );
    parse_json(std::str::from_utf8(&output.stdout).expect("UTF-8 metadata"))
        .expect("Cargo metadata JSON")
}

fn dependencies(manifest: &Path, name: &str) -> Vec<(String, Option<PathBuf>)> {
    let metadata = metadata(manifest, &["--no-deps", "--offline"]);
    let packages = metadata.as_object().unwrap()["packages"]
        .as_array()
        .unwrap();
    let member = packages
        .iter()
        .map(|v| v.as_object().unwrap())
        .find(|package| {
            Path::new(package["manifest_path"].as_str().unwrap())
                .canonicalize()
                .unwrap()
                == manifest
        })
        .expect("the audited manifest must be a Cargo package");
    assert_eq!(
        member["name"].as_str(),
        Some(name),
        "package name mismatch at {}",
        manifest.display()
    );
    member["dependencies"]
        .as_array()
        .unwrap()
        .iter()
        .map(|dependency| {
            let dep = dependency.as_object().unwrap();
            let path = dep.get("path").map(|dir| {
                Path::new(dir.as_str().unwrap())
                    .join("Cargo.toml")
                    .canonicalize()
                    .expect("dependency manifest")
            });
            assert!(
                path.is_some() || dep["source"].as_str().is_some(),
                "dependency has no source"
            );
            (dep["name"].as_str().unwrap().to_owned(), path)
        })
        .collect()
}

fn declared_violations(root: &Path) -> Vec<String> {
    let hosts: Vec<_> = [
        "crates",
        "examples/ecosystem-apps/ecosystem-app-host",
        "examples/ecosystem-apps/n1-baseline-sealer",
        "tests/stage_e_road_e001_upgrade_gate",
    ]
    .into_iter()
    .map(|rel| root.join(rel))
    .filter(|path| path.exists())
    .map(|path| path.canonicalize().unwrap())
    .collect();
    let mut violations = Vec::new();
    for sample in FROZEN_N1_SAMPLES {
        let rel = format!("{}/Cargo.toml", sample.sample_rel_dir);
        let mut pending = vec![(
            root.join(&rel).canonicalize().unwrap(),
            vec![sample.label.to_owned()],
        )];
        let mut seen = BTreeSet::new();
        while let Some((manifest, chain)) = pending.pop() {
            let package = chain.last().unwrap();
            if !seen.insert((manifest.clone(), package.clone())) {
                continue;
            }
            assert!(
                !hosts.iter().any(|host| manifest.starts_with(host)),
                "delivery manifest belongs to a host: {}",
                manifest.display()
            );
            for (name, path) in dependencies(&manifest, package) {
                // 'name' is the actual package. A Cargo alias lives in 'rename'.
                let forbidden = name.starts_with("nlos-")
                    || name.starts_with("nlos_")
                    || path
                        .as_ref()
                        .is_some_and(|p| hosts.iter().any(|host| p.starts_with(host)));
                let mut edge = chain.clone();
                edge.push(name);
                if forbidden {
                    violations.push(format!(
                        "{rel}: forbidden host dependency: {}",
                        edge.join(" -> ")
                    ));
                } else if let Some(next) = path {
                    pending.push((next, edge));
                }
            }
        }
    }
    violations.sort();
    violations
}

fn by_id(items: &JsonValue) -> BTreeMap<&str, &BTreeMap<String, JsonValue>> {
    items
        .as_array()
        .unwrap()
        .iter()
        .map(|item| {
            let object = item.as_object().unwrap();
            (object["id"].as_str().unwrap(), object)
        })
        .collect()
}

fn audit(root: &Path, offline: bool) -> Vec<String> {
    let errors = declared_violations(root);
    if !errors.is_empty() {
        return errors;
    }
    let root = root.canonicalize().unwrap();
    let kit = root.join("examples/ecosystem-drivers/ecosystem-driver-kit/Cargo.toml");
    let mut options = vec!["--all-features"];
    if offline {
        options.push("--offline");
    }
    let mut violations = Vec::new();
    let mut workspaces = BTreeMap::<_, Vec<_>>::new();
    for sample in FROZEN_N1_SAMPLES {
        let directory = root.join(sample.sample_rel_dir);
        workspaces
            .entry(directory.parent().unwrap().to_owned())
            .or_default()
            .push(sample);
    }
    for (workspace, samples) in workspaces {
        let data = metadata(&workspace.join("Cargo.toml"), &options);
        let graph = data.as_object().unwrap();
        let packages = by_id(&graph["packages"]);
        let nodes = by_id(&graph["resolve"].as_object().unwrap()["nodes"]);
        for sample in samples {
            // Unrelated host members share the workspace. Seed traversal
            // only at the exact delivery package, then follow Cargo ids.
            let manifest = root.join(sample.sample_rel_dir).join("Cargo.toml");
            let (&start, _) = packages
                .iter()
                .find(|(_, pkg)| {
                    pkg["name"].as_str() == Some(sample.label)
                        && pkg["source"] == JsonValue::Null
                        && Path::new(pkg["manifest_path"].as_str().unwrap())
                            .canonicalize()
                            .unwrap()
                            == manifest
                })
                .expect("delivery root missing from the locked graph");
            let mut pending = vec![(start, vec![sample.label])];
            let mut seen = BTreeSet::new();
            while let Some((id, chain)) = pending.pop() {
                if !seen.insert(id) {
                    continue;
                }
                for dependency in nodes[id]["dependencies"].as_array().unwrap() {
                    let next = dependency.as_str().unwrap();
                    let package = packages[next];
                    let name = package["name"].as_str().unwrap();
                    let local = package["source"] == JsonValue::Null;
                    let approved_kit = id == start
                        && sample.kind == SampleKind::UserlandDriver
                        && name == "ecosystem-driver-kit"
                        && Path::new(package["manifest_path"].as_str().unwrap())
                            .canonicalize()
                            .unwrap()
                            == kit;
                    let mut edge = chain.clone();
                    edge.push(name);
                    if name.starts_with("nlos-")
                        || name.starts_with("nlos_")
                        || (local && !approved_kit)
                    {
                        violations.push(format!(
                            "{}/Cargo.toml: forbidden resolved dependency: {}",
                            sample.sample_rel_dir,
                            edge.join(" -> ")
                        ));
                    } else {
                        pending.push((next, edge));
                    }
                }
            }
        }
    }
    violations.sort();
    violations
}

pub(super) fn violations(root: &Path) -> Vec<String> {
    // Inherit Cargo's network policy. CI prefetches all target dependencies.
    audit(root, false)
}

fn package(root: &Path, dir: &str, name: &str, deps: &str) {
    let folder = root.join(dir);
    fs::create_dir_all(folder.join("src")).unwrap();
    fs::write(folder.join("src/lib.rs"), "").unwrap();
    fs::write(folder.join("Cargo.toml"), format!(
        "[package]\nname='{name}'\nversion='0.1.0'\nedition='2024'\ndescription='nlos-task is forbidden'\n# nlos-cell\n{deps}"
    )).unwrap();
}

#[test]
fn rejects_private_app_and_driver_edges_but_ignores_unrelated_host_members() {
    let ws = TempHostWorkspace::new("dependency-audit");
    let root = ws.path();
    for sample in FROZEN_N1_SAMPLES {
        package(root, sample.sample_rel_dir, sample.label, "");
    }
    for family in ["apps", "drivers"] {
        fs::write(root.join(format!("examples/ecosystem-{family}/Cargo.toml")),
            "[workspace]\nmembers=['*']\nresolver='3'\n[workspace.dependencies]\nalias={package='nlos-task',path='../../private/task'}\n"
        ).unwrap();
    }
    package(root, "private/task", "nlos-task", "");
    package(root, "private/cell", "nlos-cell", "");
    package(root, "crates/internal", "ordinary", "");
    package(
        root,
        "examples/ecosystem-apps/n1-baseline-sealer",
        "n1-baseline-sealer",
        "[dependencies]\nalias.workspace=true\n",
    );
    package(
        root,
        "examples/ecosystem-apps/ecosystem-app-host",
        "ecosystem-app-host",
        "",
    );
    package(
        root,
        "tests/stage_e_road_e001_upgrade_gate",
        "test-host",
        "",
    );
    let kit = "examples/ecosystem-drivers/ecosystem-driver-kit";
    package(
        root,
        kit,
        "ecosystem-driver-kit",
        "[dependencies]\nsha2='0.11'\n",
    );
    package(
        root,
        "examples/ecosystem-drivers/mcp-bridge-driver",
        "mcp-bridge-driver",
        "[dependencies]\necosystem-driver-kit={path='../ecosystem-driver-kit'}\n",
    );
    assert_eq!(declared_violations(root), Vec::<String>::new());

    package(
        root,
        "examples/ecosystem-apps/field-survey-app",
        "field-survey-app",
        "[build-dependencies]\nalias.workspace=true\n\
         tool={package='ecosystem-app-host',path='../ecosystem-app-host'}\n\
         n1-baseline-sealer={path='../n1-baseline-sealer'}\n",
    );
    package(
        root,
        "examples/ecosystem-apps/knowledge-observatory-app",
        "knowledge-observatory-app",
        "[dependencies]\nordinary={path='../../../crates/internal'}\n",
    );
    package(
        root,
        kit,
        "ecosystem-driver-kit",
        "[target.'cfg(windows)'.dependencies]\nrenamed={package='nlos-cell',path='../../../private/cell',optional=true}\n",
    );
    package(
        root,
        "examples/ecosystem-drivers/openai-compat-driver",
        "openai-compat-driver",
        "[dev-dependencies]\nalias.workspace=true\n\
         test-host={path='../../../tests/stage_e_road_e001_upgrade_gate'}\n\
         remote={package='nlos-resource',version='0.1'}\n",
    );
    let errors = declared_violations(root);
    assert_eq!(errors.len(), 8, "{errors:?}");
    for expected in [
        "field-survey-app -> nlos-task",
        "field-survey-app -> ecosystem-app-host",
        "field-survey-app -> n1-baseline-sealer",
        "knowledge-observatory-app -> ordinary",
        "mcp-bridge-driver -> ecosystem-driver-kit -> nlos-cell",
        "openai-compat-driver -> nlos-task",
        "openai-compat-driver -> test-host",
        "openai-compat-driver -> nlos-resource",
    ] {
        assert!(
            errors.iter().any(|err| err.ends_with(expected)),
            "{errors:?}"
        );
    }
    assert!(!root.join("examples/ecosystem-apps/Cargo.lock").exists());
    assert!(!root.join("examples/ecosystem-drivers/Cargo.lock").exists());
}

#[test]
fn rejects_resolved_registry_patches_on_native_and_other_targets() {
    let ws = TempHostWorkspace::new("dependency-patch");
    let root = ws.path();
    for sample in FROZEN_N1_SAMPLES {
        package(root, sample.sample_rel_dir, sample.label, "");
    }
    // Neither declaration mentions a private crate or a local path. Only
    // resolution reveals the replacement, one off-platform and one via kit.
    package(root, "crates/ordinary", "ordinary", "");
    package(root, "private/helper", "helper", "");
    package(root, "private/task", "nlos-task", "");
    package(
        root,
        "examples/ecosystem-apps/ecosystem-app-host",
        "ecosystem-app-host",
        "[dependencies]\nnlos-task={path='../../../private/task'}\n",
    );
    package(
        root,
        "examples/ecosystem-apps/field-survey-app",
        "field-survey-app",
        "[target.'cfg(windows)'.dependencies]\nordinary={version='=0.1.0',optional=true}\n",
    );
    package(
        root,
        "examples/ecosystem-drivers/mcp-bridge-driver",
        "mcp-bridge-driver",
        "[dependencies]\necosystem-driver-kit={path='../ecosystem-driver-kit'}\n",
    );
    package(
        root,
        "examples/ecosystem-drivers/ecosystem-driver-kit",
        "ecosystem-driver-kit",
        "[build-dependencies]\nalias={package='helper',version='=0.1.0'}\n",
    );
    for (family, patch) in [
        ("apps", "ordinary={path='../../crates/ordinary'}"),
        ("drivers", "helper={path='../../private/helper'}"),
    ] {
        let dir = root.join(format!("examples/ecosystem-{family}"));
        fs::write(
            dir.join("Cargo.toml"),
            format!("[workspace]\nmembers=['*']\nresolver='3'\n[patch.crates-io]\n{patch}\n"),
        )
        .unwrap();
        assert!(
            Command::new(env!("CARGO"))
                .current_dir(dir)
                .args(["generate-lockfile", "--offline"])
                .status()
                .unwrap()
                .success()
        );
    }
    assert_eq!(declared_violations(root), Vec::<String>::new());
    let errors = audit(root, true);
    assert_eq!(errors.len(), 2, "{errors:?}");
    for expected in [
        "field-survey-app -> ordinary",
        "mcp-bridge-driver -> ecosystem-driver-kit -> helper",
    ] {
        assert!(
            errors.iter().any(|err| err.ends_with(expected)),
            "{errors:?}"
        );
    }
}
