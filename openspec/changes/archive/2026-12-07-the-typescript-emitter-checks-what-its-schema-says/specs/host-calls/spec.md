# Spec Delta

## MODIFIED Requirements

### Requirement: An ask for uploads not of its version is refused before any call

weir SHALL refuse, before any call, an ask for uploads of no file, of more than 64 files, of a file whose fingerprint is not 64 lowercase hexadecimal characters, or of a file whose size is past 9007199254740991. The refusal SHALL name the body's fault and none of its values, and weir SHALL send nothing.

#### Scenario: Too many files asked
- **WHEN** a caller asks for the uploads of 65 files
- **THEN** weir refuses, naming the file uploads call's body, and no connection reaches the Worker

#### Scenario: A fingerprint in upper case asked
- **WHEN** a caller asks for the upload of one file whose fingerprint holds an upper-case letter
- **THEN** weir refuses, naming the file uploads call's body and not the fingerprint, and no connection reaches the Worker

#### Scenario: A size past what JavaScript holds asked
- **WHEN** a caller asks for the upload of one file of 9007199254740992 bytes
- **THEN** weir refuses, naming the file uploads call's body and not the size, and no connection reaches the Worker
