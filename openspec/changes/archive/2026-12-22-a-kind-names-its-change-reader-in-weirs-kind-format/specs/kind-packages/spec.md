# Spec Delta

## ADDED Requirements

### Requirement: A package names its change reader by a plugin's name and no part of it
A package whose kind names a change reader SHALL read with that name as
written, whether or not the package holds a file of that name. The name
is no part of the package: `read-package` SHALL look for no plugin, and
the content hash SHALL be over the package's own files alone, the name
among the bytes of its `kind.toml`
(a-package-holds-one-kind-whole-and-refers-to-nothing-outside-itself,
a-packages-content-hash-is-one-function).

#### Scenario: A package of a kind that names its change reader
- **WHEN** a package of the simple kind `propose`, and one of the statechart kind `persona`, each hold only the parts their kind names and declare `change_reader = "openspec"`, and each is read from a folder and from its paths and bytes
- **THEN** both reads of each give its kind with the change reader `openspec` and one content hash, the hash of the package's own files

#### Scenario: A package that names a change reader by a path
- **WHEN** a package holds `change-reader.toml` and its kind declares `change_reader = "change-reader.toml"`
- **THEN** the package is refused naming that kind's `change_reader`, as `read-kinds` names it
