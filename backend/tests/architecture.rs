//! Enforces the dependency rules of `.agents/rules/architecture.md` by reading the sources.
//! Cross-layer and cross-module paths must be written as `crate::...` so they can be checked.

use std::fs;
use std::path::{Path, PathBuf};

const FRAMEWORK_CRATES: &[&str] = &[
    "axum",
    "sqlx",
    "tower",
    "tower_http",
    "hyper",
    "redis",
    "reqwest",
    "rig",
    "tracing",
];

#[derive(Debug, PartialEq)]
enum Layer {
    Domain,
    App,
    Infra,
    Facade,
}

#[test]
fn modules_and_layers_respect_the_dependency_rules() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut violations = Vec::new();

    for file in rust_files(&root.join("shared")) {
        for (module, _) in module_references(&read(&file)) {
            violations.push(format!("{}: shared imports module `{module}`", rel(&file)));
        }
    }

    for file in rust_files(&root.join("modules")) {
        let Some((own, layer)) = locate(&root, &file) else {
            continue;
        };
        let source = read(&file);

        if matches!(layer, Layer::Domain | Layer::App) {
            for name in FRAMEWORK_CRATES {
                if mentions(&source, &format!("{name}::")) {
                    violations.push(format!("{}: {layer:?} uses `{name}`", rel(&file)));
                }
            }
            if mentions(&source, "infra::") {
                violations.push(format!("{}: {layer:?} reaches into infra", rel(&file)));
            }
        }

        for (module, target) in module_references(&source) {
            let other = module != own;
            let broken = match layer {
                Layer::Domain => target != "domain",
                Layer::App => target == "infra" || (other && target != "domain"),
                Layer::Infra => other && target != "domain",
                Layer::Facade => false,
            };
            if broken {
                violations.push(format!(
                    "{}: {layer:?} of `{own}` imports `{module}::{target}`",
                    rel(&file)
                ));
            }
        }
        if layer == Layer::Domain && mentions(&source, "app::") {
            violations.push(format!("{}: domain imports app", rel(&file)));
        }
    }

    assert!(violations.is_empty(), "{}", violations.join("\n"));
}

fn locate(root: &Path, file: &Path) -> Option<(String, Layer)> {
    let parts: Vec<String> = file
        .strip_prefix(root.join("modules"))
        .ok()?
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();

    match parts.as_slice() {
        [module, layer, ..] if layer == "domain" => Some((module.clone(), Layer::Domain)),
        [module, layer, ..] if layer == "app" => Some((module.clone(), Layer::App)),
        [module, layer, ..] if layer == "infra" => Some((module.clone(), Layer::Infra)),
        [module, _] => Some((module.clone(), Layer::Facade)),
        _ => None,
    }
}

/// Every `crate::modules::<module>::<target>` path in the source.
fn module_references(source: &str) -> Vec<(String, String)> {
    let ident = |s: &str| -> String {
        s.chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect()
    };

    source
        .match_indices("crate::modules::")
        .map(|(at, prefix)| {
            let rest = &source[at + prefix.len()..];
            let module = ident(rest);
            let target = rest[module.len()..]
                .strip_prefix("::")
                .map(ident)
                .unwrap_or_default();
            (module, target)
        })
        .collect()
}

// A path segment, not a suffix of a longer identifier (`my_axum::` is not `axum::`).
fn mentions(source: &str, path: &str) -> bool {
    source.match_indices(path).any(|(at, _)| {
        source[..at]
            .chars()
            .next_back()
            .is_none_or(|c| !(c.is_alphanumeric() || c == '_'))
    })
}

fn rust_files(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .flatten()
        .flat_map(|entry| {
            let path = entry.path();
            if path.is_dir() {
                rust_files(&path)
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                vec![path]
            } else {
                Vec::new()
            }
        })
        .collect()
}

fn read(file: &Path) -> String {
    fs::read_to_string(file).unwrap()
}

fn rel(file: &Path) -> String {
    file.strip_prefix(env!("CARGO_MANIFEST_DIR"))
        .unwrap_or(file)
        .display()
        .to_string()
}

#[test]
fn the_checker_catches_violations() {
    assert!(mentions("use axum::Router;", "axum::"));
    assert!(!mentions("use my_axum::Router;", "axum::"));
    assert_eq!(
        module_references("use crate::modules::auth::infra::postgres;"),
        vec![("auth".to_string(), "infra".to_string())]
    );
}
