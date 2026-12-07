# Spec Delta

## MODIFIED Requirements

### Requirement: A file is named by its fingerprint and its size

`fingerprint` SHALL be 64 lowercase hexadecimal characters, the SHA-256 of the file's bytes, and `size` an integer from 0 to 9007199254740991, each a definition of `shared.schema.json`. A file uploads request's `files` SHALL hold from 1 to 64 files.

#### Scenario: A fingerprint in upper case
- **WHEN** weir's test holds to `FileUploadsRequest` a request whose one file's fingerprint holds an upper-case letter
- **THEN** the schema refuses it

#### Scenario: A negative size
- **WHEN** weir's test holds to `FileUploadsRequest` a request whose one file's size is -1
- **THEN** the schema refuses it

#### Scenario: A size past what JavaScript holds
- **WHEN** weir's test holds to `FileUploadsRequest` a request whose one file's size is 9007199254740992, and one whose size is 9007199254740991
- **THEN** the schema refuses the first and takes the second

#### Scenario: Too many files
- **WHEN** weir's test holds to `FileUploadsRequest` a request of 65 files, and one of 64
- **THEN** the schema refuses the first and takes the second

#### Scenario: No file
- **WHEN** weir's test holds to `FileUploadsRequest` a request whose `files` is empty
- **THEN** the schema refuses it
