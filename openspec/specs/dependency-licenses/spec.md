# dependency-licenses Specification

## Purpose
The gate's read of the license of each crate that weir's build takes and of each package that its emitter bundles, so that no dependency binds weir's own license, MIT OR Apache-2.0, and the form in which one dependency passes with a license off the list.

## Requirements

### Requirement: The gate fails a crate whose license is not on the list

`root:lint-licenses` SHALL read, with cargo-deny, the license of each crate that the workspace's build resolves, for every target and every feature, against the list `allow` of `deny.toml`. It SHALL fail where a crate has no license, or only licenses off the list, unless `deny.toml` names that crate. It SHALL be tagged `check-static`, so each branch's gate runs it (`a-tools-dependencies-leave-its-license-free`).

#### Scenario: A crate with one license of two on the list
- **WHEN** a crate that the build resolves gives the license `MIT OR GPL-3.0`
- **THEN** `root:lint-licenses` passes the crate

#### Scenario: A crate with a license off the list
- **WHEN** a crate that the build resolves, and that `deny.toml` does not name, gives no license, or only `GPL-3.0`
- **THEN** cargo-deny names the crate, and `root:lint-licenses` fails

### Requirement: A license off the list passes for one named crate alone

`deny.toml` SHALL take a license that is off its list only in an exception that names one crate and that license, with the reason in the comment above it, and SHALL never add the license to the list for it. It SHALL take a crate whose manifest gives no license only in a clarification that names the crate, its license and the file of the crate's repository that holds the license (`a-license-check-passes-a-license-off-its-list-only-for-a-dependency-it-names`).

#### Scenario: The one crate under MPL-2.0
- **WHEN** `root:lint-licenses` reads `version-ranges`, whose license is MPL-2.0 and which `deny.toml` names in an exception for MPL-2.0
- **THEN** it passes the crate

#### Scenario: A second crate under MPL-2.0
- **WHEN** the build comes to resolve another crate whose only license is MPL-2.0, and `deny.toml` does not name it
- **THEN** `root:lint-licenses` fails, naming that crate

#### Scenario: A crate with no license in its manifest
- **WHEN** `root:lint-licenses` reads `livestore`, whose manifest gives no license and which `deny.toml` clarifies as Apache-2.0 by its repository's `LICENSE`
- **THEN** it passes the crate

### Requirement: The gate holds each bundled package to the same list

`schema-effect:lint-licenses` SHALL read the license of each package that weir-schema's emitter bundles, its dependencies and each package that they take, against the list `allow` of `deny.toml`. A package SHALL pass where its license is on the list, an OR with one side on it, or an AND with each side on it. The task SHALL fail for every other package, naming it and its license. No exception of `deny.toml` SHALL pass a package, and a devDependency SHALL not be read.

#### Scenario: Packages that pass
- **WHEN** `schema-effect:lint-licenses-cases` runs the check over a package under `MIT`, one under `(MIT OR GPL-3.0-only)` and one under `MIT AND Zlib`
- **THEN** it passes each

#### Scenario: Packages that fail
- **WHEN** `schema-effect:lint-licenses-cases` runs the check over a package under `GPL-3.0-only`, one under `MIT AND GPL-3.0-only`, one with no license, one under `MPL-2.0`, and one under MIT that takes a package under `GPL-3.0-only`
- **THEN** it fails each

#### Scenario: A tool of the build
- **WHEN** `schema-effect:lint-licenses-cases` runs the check over a project whose one devDependency is under `GPL-3.0-only`
- **THEN** it passes
