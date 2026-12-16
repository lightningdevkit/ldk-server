// This file is Copyright its original authors, visible in version control
// history.
//
// This file is licensed under the Apache License, Version 2.0 <LICENSE-APACHE
// or http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your option.
// You may not use this file except in accordance with one or both of these
// licenses.

//! The release image compiles the workspace from a filtered context. A member
//! that is missing from the dependency-cache stage, or whose compile-time
//! `include_str!` target is dockerignored, fails `docker build`.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

#[test]
fn dockerfile_can_compile_every_workspace_member() {
	let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").canonicalize().unwrap();
	let dockerfile = fs::read_to_string(root.join("Dockerfile")).unwrap();
	let dockerignore = fs::read_to_string(root.join(".dockerignore")).unwrap();
	let workspace = fs::read_to_string(root.join("Cargo.toml")).unwrap();
	let members = workspace_members(&workspace);

	assert!(dockerfile.contains("cargo build"), "Dockerfile never builds the workspace");
	let dependency_stage = dockerfile.split("cargo build").next().unwrap();
	let created_dirs = mkdir_dirs(dependency_stage);

	for member in &members {
		let manifest = format!("COPY {member}/Cargo.toml {member}/Cargo.toml");
		assert!(
			dependency_stage.lines().any(|line| line.trim() == manifest),
			"dependency cache is missing `{manifest}`"
		);

		let source_dir = format!("{member}/src");
		assert!(
			created_dirs.contains(&source_dir),
			"dependency cache does not create {source_dir}"
		);

		let entry = source_entry(&root, member);
		assert!(
			dependency_stage.contains(&format!("> {entry}")),
			"dependency cache does not create a dummy {entry}"
		);

		// Cargo reads a manifest `build` key before the script exists on disk, so a
		// declared build.rs has to be copied with the manifests. An undeclared
		// build.rs is picked up later, when `COPY . .` brings in the real crate.
		if manifest_declares_build_script(&root, member) {
			let build_script = format!("COPY {member}/build.rs {member}/build.rs");
			assert!(
				dependency_stage.lines().any(|line| line.trim() == build_script),
				"dependency cache is missing `{build_script}`"
			);
		}

		if lib_embeds_readme(&root, member) {
			assert!(
				dockerignore_keeps_readme(&dockerignore, member),
				".dockerignore drops {member}/README.md, which the crate embeds with include_str!"
			);
		}
	}

	let touched = touched_sources(&dockerfile);
	for package in compiled_packages(&root, &dockerfile) {
		let entry = source_entry(&root, &package);
		assert!(
			touched.contains(&entry),
			"release rebuild does not touch {entry} after copying the real sources"
		);
	}
}

fn workspace_members(workspace_toml: &str) -> Vec<String> {
	let mut members = Vec::new();
	let mut in_members = false;
	for line in workspace_toml.lines() {
		let trimmed = line.trim();
		if !in_members {
			in_members = trimmed.starts_with("members");
			if !in_members {
				continue;
			}
		}
		members.extend(quoted_strings(trimmed));
		if trimmed.contains(']') {
			break;
		}
	}
	assert!(!members.is_empty(), "workspace members could not be parsed from the root Cargo.toml");
	members
}

fn quoted_strings(line: &str) -> Vec<String> {
	line.split('"').skip(1).step_by(2).map(str::to_string).collect()
}

fn mkdir_dirs(dependency_stage: &str) -> BTreeSet<String> {
	let flattened = dependency_stage.replace("\\\n", " ");
	let mkdir = flattened.split("mkdir -p ").nth(1).unwrap_or_default();
	let args = mkdir.split("&&").next().unwrap_or_default();
	args.split_whitespace().map(str::to_string).collect()
}

fn manifest_declares_build_script(root: &Path, member: &str) -> bool {
	let manifest = fs::read_to_string(root.join(member).join("Cargo.toml"))
		.unwrap_or_else(|err| panic!("failed to read {member}/Cargo.toml: {err}"));
	manifest.lines().any(|line| line.trim().starts_with("build = \"build.rs\""))
}

fn source_entry(root: &Path, member: &str) -> String {
	let library = format!("{member}/src/lib.rs");
	if root.join(&library).is_file() {
		library
	} else {
		format!("{member}/src/main.rs")
	}
}

fn lib_embeds_readme(root: &Path, member: &str) -> bool {
	let Ok(source) = fs::read_to_string(root.join(member).join("src/lib.rs")) else {
		return false;
	};
	let compiled = source.split("#[cfg(test)]").next().unwrap_or("");
	compiled.contains("include_str!(\"../README.md\")")
}

/// Dockerignore uses the last matching pattern. `*.md` excludes the readme, so
/// the crate exception has to appear later in the file.
fn dockerignore_keeps_readme(dockerignore: &str, member: &str) -> bool {
	let exception = format!("!{member}/README.md");
	let mut markdown_is_excluded = false;
	for line in dockerignore.lines() {
		if line == "*.md" {
			markdown_is_excluded = true;
		}
		if markdown_is_excluded && line == exception {
			return true;
		}
	}
	false
}

fn touched_sources(dockerfile: &str) -> BTreeSet<String> {
	let flattened = dockerfile.replace("\\\n", " ");
	let mut sources = BTreeSet::new();
	for command in flattened.split("RUN touch ").skip(1) {
		let args = command.split("&&").next().unwrap_or_default();
		sources.extend(
			args.split_whitespace().filter(|token| token.contains("/src/")).map(str::to_string),
		);
	}
	sources
}

fn compiled_packages(root: &Path, dockerfile: &str) -> BTreeSet<String> {
	let mut packages = BTreeSet::new();
	for line in dockerfile.lines() {
		let trimmed = line.trim().trim_end_matches('\\').trim();
		if let Some(package) = trimmed.strip_prefix("-p ") {
			let package = package.trim().trim_end_matches(';');
			collect_path_deps(root, package, &mut packages);
		}
	}
	assert!(!packages.is_empty(), "Dockerfile does not select any packages with -p");
	packages
}

fn collect_path_deps(root: &Path, package: &str, packages: &mut BTreeSet<String>) {
	if !packages.insert(package.to_string()) {
		return;
	}
	let manifest = fs::read_to_string(root.join(package).join("Cargo.toml"))
		.unwrap_or_else(|err| panic!("failed to read {package}/Cargo.toml: {err}"));
	for line in manifest.lines() {
		let Some(rest) = line.split("path = \"").nth(1) else {
			continue;
		};
		let Some(path) = rest.split('"').next() else {
			continue;
		};
		if let Some(dependency) = path.strip_prefix("../") {
			collect_path_deps(root, dependency, packages);
		}
	}
}
