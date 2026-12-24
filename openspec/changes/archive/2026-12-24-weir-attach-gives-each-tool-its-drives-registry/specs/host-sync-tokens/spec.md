# Spec Delta

## ADDED Requirements

### Requirement: A sync token keeps the registry that its answer names

Where the Worker's answer to a sync token's ask names the drive's registry, the sync token that weir gives SHALL keep it: the registry's `name`, the drive's `path` in it and whether it is `hosted`, each as the answer gives it. Where the answer's `registry` is null, or the answer holds none, the token SHALL hold no registry.

#### Scenario: A token whose answer names a registry
- **WHEN** the Worker answers a sync token's ask for `test_atlas` with a `registry` of the name `registry.example/acme`, the path `shop` and `hosted` true
- **THEN** the token that weir gives holds that name, that path and `hosted` true

#### Scenario: A registry that is not the hosted one
- **WHEN** the Worker answers a sync token's ask for `test_atlas` with a `registry` of the name `registry.example/acme`, the path `shop` and `hosted` false
- **THEN** the token that weir gives holds that name, that path and `hosted` false

#### Scenario: A token whose answer names no registry
- **WHEN** the Worker answers one sync token's ask with `registry` null, and another with no `registry`
- **THEN** weir gives each token, and neither holds a registry

#### Scenario: A registry of another form
- **WHEN** the Worker answers a sync token's ask with 200 and a `registry` that lacks `path`
- **THEN** the call fails, naming the sync token call, and gives no token

### Requirement: A held token gives its registry back

Where weir gives a held sync token back with no call, the token SHALL hold the registry that it held. A renewed token SHALL hold the registry of its own answer alone.

#### Scenario: A held token with a registry, not due
- **WHEN** the caller asks for a sync token of `test_atlas`, holding one for `test_atlas` with ten minutes left and the registry `registry.example/acme`
- **THEN** weir gives the held token with that registry, and no connection reaches the Worker

#### Scenario: A registry changed at the renewal
- **WHEN** the caller asks for a sync token of `test_atlas`, holding one with four minutes left and the registry `registry.example/acme`, and the Worker's answer names `registry.example/other`
- **THEN** the new token holds `registry.example/other`
