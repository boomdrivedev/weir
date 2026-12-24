# Spec Delta

## ADDED Requirements

### Requirement: The command copies a host's attachments into weir's folder

`weir attachments copy --from <folder>` SHALL copy the attachments of `<folder>`, an absolute path, into weir's folder, formed from the command's own `XDG_CONFIG_HOME` and `HOME`. It SHALL print one line for each file, naming the file and whether it was copied, stands already or was not copied and why, and no byte of a key. It SHALL exit 0 where each file was copied or stands, 1 where any was not or the copy could not begin, and 2 for a usage error.

#### Scenario: A host's attachments copied by the command
- **WHEN** the command copies a folder that holds the files of `acct-1` and `acct-2`, with a store that holds the key of each
- **THEN** it prints a line for each, naming the file in weir's folder as copied, and exits 0

#### Scenario: One file not copied
- **WHEN** the store holds the key of `acct-2` alone
- **THEN** the command prints that `acct-1`'s file was not copied and why, copies the other, and exits 1

#### Scenario: A usage error
- **WHEN** the command runs with no `--from`, and with `--from accounts`
- **THEN** it prints its usage on standard error, copies nothing and exits 2
