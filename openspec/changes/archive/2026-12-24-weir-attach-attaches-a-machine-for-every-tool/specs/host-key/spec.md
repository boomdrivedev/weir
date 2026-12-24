# Spec Delta

## REMOVED Requirements

### Requirement: An attach takes the kept key, or a new one only on the caller's ask

**Reason**: It kept a key made new before the cloud took it, so a refused attach lost the account's key. The one flow of `machine-attach` holds the rule of an attach's key.

**Migration**: An attach goes through the flow, whose requirements "An attach sends the key kept for its account" and "A key made new is kept only once the cloud takes it" hold the rule. A caller that only needs a key kept for a path, such as a test, makes one, keeps it and reads it back.
