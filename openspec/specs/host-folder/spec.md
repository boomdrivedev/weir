# host-folder Specification

## Purpose
The one folder of a host's `host.toml` files, which weir forms for every tool from two values that its caller gives, and the copy into it of the attachments that a host keeps in another folder, so that a host moves to it with each store still syncing.

## Requirements

### Requirement: weir forms the folder from the two values its caller gives

weir SHALL form the folder of the host's `host.toml` files from the values of `XDG_CONFIG_HOME` and `HOME` that its caller gives: `weir` in `XDG_CONFIG_HOME` where that is an absolute path, else `.config/weir` in `HOME`. Where `XDG_CONFIG_HOME` is not an absolute path and `HOME` is not one either, weir SHALL refuse, naming both. It SHALL read no environment variable itself.

#### Scenario: The folder of each pair of values
- **WHEN** weir forms the folder from `/x/config` and `/home/example`, from no value and `/home/example`, from an empty value and `/home/example`, and from `config` and `/home/example`
- **THEN** the first is `/x/config/weir`, and each other is `/home/example/.config/weir`

#### Scenario: Neither value is an absolute path
- **WHEN** weir forms the folder from `config` and no value, and from no value and `home`
- **THEN** it refuses each, naming `XDG_CONFIG_HOME` and `HOME`

### Requirement: The folder names the host's own file and each account's

The folder SHALL give the path of the host's own `host.toml`, at its top, its folder `accounts`, and the path of an account's file, `accounts/<account id>/host.toml`. weir SHALL refuse an account's id that is not one or more letters, digits, `-` and `_`, naming it.

#### Scenario: The files of a folder
- **WHEN** weir gives the files of `/x/config/weir` for the account `acct-1`
- **THEN** they are `/x/config/weir/host.toml` and `/x/config/weir/accounts/acct-1/host.toml`

#### Scenario: An account's id that names no folder
- **WHEN** weir is asked for the file of the account `../acct`, and of an account whose id is empty
- **THEN** it refuses each, naming the id

### Requirement: weir copies another folder's attachments with their keys

Given another folder of `host.toml` files, weir SHALL copy the host's own file and each account's file, byte for byte, into its own folder. Before it writes a file, it SHALL keep the file's keys again under the new path's names and read each back: an account's host key, and the id key of each drive that the own file lists and the store holds. It SHALL leave the other folder, its files and its keys as they were, and SHALL answer each file copied.

#### Scenario: An attached host copied
- **WHEN** another folder holds the files of `acct-1` and `acct-2`, each with its key kept, and weir copies it into an empty folder
- **THEN** each file stands in weir's folder with the same bytes, the key kept for each new path gives the `host_id` that its file names, and the other folder's files and keys are as they were

#### Scenario: A host's own drives copied
- **WHEN** another folder's own `host.toml` lists a drive that weir made there, and weir copies the folder
- **THEN** the own file stands in weir's folder, and weir signs the drive's join from weir's folder as it did from the other

### Requirement: A copy leaves what stands and names what it could not copy

weir SHALL leave a file that stands in its own folder already, and its key, and SHALL answer it as standing. It SHALL not copy a file that does not read, an account's file whose key the store does not hold or holds for another host, or one whose keys do not read back, and SHALL answer each with why. One file's refusal SHALL not stop the copy of another.

#### Scenario: A copy run twice
- **WHEN** weir copies a folder, the file in weir's folder then changes, and weir copies the folder again
- **THEN** the second copy answers the file as standing, and leaves it and its key as they were

#### Scenario: An account whose key is not there
- **WHEN** another folder holds the files of `acct-1`, whose key the store does not hold, and of `acct-2`, whose key it holds, and weir copies the folder
- **THEN** it copies the file of `acct-2`, writes no file for `acct-1`, and answers why, naming that file

#### Scenario: Another folder that is not there
- **WHEN** weir is asked to copy a folder that does not exist, or its own folder
- **THEN** it refuses, naming the folder, and writes nothing
