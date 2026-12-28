# machine-attach Specification

## Purpose
The one flow that attaches a machine to an account of the cloud for every tool: the check of the machine, the sign-in or the attach code made in advance, the choice of the machine's key, the attach, the proofs of its own drives, the write of the account's `host.toml` and the one form of the answer.

## Requirements

### Requirement: One flow attaches a machine by a code or by a sign-in

weir SHALL attach a machine in one flow, for the calls' words, the folder, the machine's name, the credential store, the halt and the cloud's address that its caller gives. Given an attach code, it SHALL attach with that code. Given none, it SHALL sign the machine in and attach with the code that the sign-in gives. It SHALL print nothing, and SHALL give its caller each step that a person must read as a value.

#### Scenario: A machine attached by a code
- **WHEN** a caller attaches the machine `studio` with an attach code of `acct-1`, in an empty folder
- **THEN** the Worker receives the attach alone, and `accounts/acct-1/host.toml` names the host whose key is kept for it, `acct-1`, the Worker's origin and the answer's drives

#### Scenario: A machine attached by a sign-in
- **WHEN** a caller attaches the machine `studio` with no code, and the Worker gives an attach code of `acct-1` at the first ask
- **THEN** the caller is given the sign-in code, the confirm page's address, the link and the lapse before that ask, and the file is as an attach by a code writes it

### Requirement: An attach code names its account, and one of another form is refused

weir SHALL read an attach code as `bda1.<account>.<id>.<secret>`: four parts split at `.`, the account's id one that names a folder, the code's id not empty and with no whitespace, and the secret 43 characters of `A-Za-z0-9_-`. It SHALL refuse any other code before anything is sent, in words that hold no part of the code.

#### Scenario: The account of a code
- **WHEN** weir reads the account of `bda1.acct-1.code-1.` followed by 43 characters of base64url
- **THEN** it is `acct-1`

#### Scenario: Codes of another form
- **WHEN** a caller attaches with an empty code, one of three parts, one of five, one that begins `bda2.`, one with an empty account, one whose account is `../a`, one whose id holds a space, and one whose secret is 42 characters
- **THEN** weir refuses each, no request reaches the Worker, and no word holds a part of the code

### Requirement: The machine is checked before a sign-in starts or a code is sent

Before it starts a sign-in or sends a code, weir SHALL refuse an address that is no origin of the cloud, a machine's name not of 1 to 255 characters, a `host.toml` of the folder that does not read, an account's file that no attach wrote, a folder it cannot write in, and a credential store that does not give back a key made for the check. It SHALL delete that key again. A refusal SHALL leave each file and each key as they were.

#### Scenario: A host.toml that does not read
- **WHEN** a caller attaches with no code while the file of `acct-2` does not read
- **THEN** weir refuses, naming the file, and no request reaches the Worker

#### Scenario: A file that a person wrote
- **WHEN** a caller attaches with a code of `acct-1` while the file of `acct-1` does not begin with the attach's line
- **THEN** weir refuses, naming the file, its bytes are as they were, and no request reaches the Worker

#### Scenario: A store that gives another key back
- **WHEN** a caller attaches with a code, and once with none, with a store that gives another key back
- **THEN** weir refuses each, naming the store, and no request reaches the Worker

#### Scenario: The key of the check
- **WHEN** a machine is attached, and another attach is refused by the Worker
- **THEN** the store holds no key made for a check

### Requirement: A sign-in asks for its attach code until a person confirms it

A sign-in SHALL ask for a sign-in code, give it to its caller, and then ask for the sign-in's attach code, waiting the answer's interval before each ask, until the Worker gives one. An ask that fails in a way that passes SHALL be asked again at the next interval. A refusal, the caller's halt, and 15 minutes from the sign-in code SHALL each end the sign-in, and no attach SHALL then be sent.

#### Scenario: A sign-in confirmed at the third ask
- **WHEN** the Worker answers two asks with a null code and the third with an attach code
- **THEN** weir attaches with that code, after three asks, each at least the interval after the one before

#### Scenario: A cloud away for one ask
- **WHEN** an ask for the attach code is answered 503 at each try, and the next ask gives an attach code
- **THEN** weir attaches with that code

#### Scenario: A sign-in that lapsed
- **WHEN** the Worker answers an ask for the attach code 403 with the refusal `lapsed`
- **THEN** the flow is refused with the refusal's words, no attach is sent, and no file and no key is changed

#### Scenario: A halt while a person confirms
- **WHEN** the caller sets its halt while a sign-in waits for its next ask
- **THEN** the flow ends within a second as halted, and no further request reaches the Worker

#### Scenario: A cloud that never answers again
- **WHEN** no ask is answered after the sign-in code, and the sign-in's whole time passes
- **THEN** the flow is refused, naming the attach code call and that time

### Requirement: An attach sends the key kept for its account

weir SHALL send the key kept for the account's `host.toml` where that file stands and the key gives the host that it names, whatever cloud the file names. It SHALL send a key made new where no file of the account stands, where the store holds no such key, or where its caller asks for a new key. It SHALL send no key of another account.

#### Scenario: A machine attached again
- **WHEN** a machine attached to `acct-1` attaches again with a new code of `acct-1`
- **THEN** the same key is sent, and the file names the same host

#### Scenario: A cloud that moved
- **WHEN** the file of `acct-1` names `https://old.example`, and the machine attaches at the Worker's origin with a code of `acct-1`
- **THEN** the same key is sent, and the file names the same host and the Worker's origin

#### Scenario: A second account
- **WHEN** a machine attached to `acct-1` attaches with a code of `acct-2`
- **THEN** a key made new is sent, and the file and the key of `acct-1` are as they were

#### Scenario: A new key asked for
- **WHEN** a machine attached to `acct-1` attaches with a code of `acct-1` and a new key asked for
- **THEN** a key made new is sent, and the store keeps it for the file, which names its host

### Requirement: A key made new is kept only once the cloud takes it

weir SHALL keep a key made new, in place of any kept for the account's file, only after the Worker takes the attach, and SHALL read it back before it writes the file. A refused attach SHALL leave each key and each `host.toml` as they were. Where the file cannot be written, weir SHALL put back the key that the file names. An answer that names another account than the code's SHALL keep no key and write no file.

#### Scenario: A refused attach
- **WHEN** a machine attached to `acct-1` attaches with a new key asked for, and the Worker answers 403 with the refusal `another-account`
- **THEN** the flow is refused with the refusal's words, and the file and its key are as they were

#### Scenario: A file that cannot be written after the attach
- **WHEN** a machine attached to `acct-1` attaches with a new key asked for, and the file cannot be written once the Worker took the key
- **THEN** the flow is refused, naming the host, the account and the file, the store keeps the key that the file names, and the file is as it was

#### Scenario: Another account named
- **WHEN** the Worker answers an attach with a code of `acct-1` naming the account `acct-2`
- **THEN** the flow is refused, naming both accounts, no key is kept and no file is written

### Requirement: A machine that was removed joins again as a new machine

Where the Worker refuses an attach with `removed`, weir SHALL make a key and send the same code once more with it, and the answer to that call SHALL be final. Once the Worker takes it, weir SHALL keep that key in place of the removed one, and SHALL give its caller the step that says that the machine was removed and joins again as a new machine. No other refusal and no other call SHALL replace a key.

#### Scenario: A removed machine attached again
- **WHEN** the Worker answers an attach of the kept key 403 with the refusal `removed`, and takes the next attach
- **THEN** two attaches reached the Worker, with one code and two keys, the store keeps the second key, the file names its host, and the caller was given the step

#### Scenario: A machine refused twice
- **WHEN** the Worker answers both attaches with the refusal `removed`
- **THEN** the flow is refused with the refusal's words after two attaches, the file and its key are as they were, and the caller was given no such step

### Requirement: An attach signs the join of each of the host's own drives

Before it sends the attach, weir SHALL sign the join to the code's account of each drive that the host's own `host.toml` lists and no account holds, and SHALL give its caller, with the attached machine, each such drive's id, its name and its proof, or why it cannot join. A drive that cannot join SHALL not stop the attach.

#### Scenario: A machine with two drives of its own
- **WHEN** a machine whose own file lists a drive that weir made and the drive `0193-c2` attaches to `acct-1`
- **THEN** it is attached, and the caller is given the made drive with a proof that weir's check holds as its join to `acct-1`, and `0193-c2` as one that cannot join

### Requirement: The attach writes the account's host.toml and no other file

weir SHALL write the account's `host.toml` with the attach's answer, the origin of the address given and the tools' own keys of the file it replaces. It SHALL make the account's folder where none is, and SHALL write no other file of the folder. Once the file is written it SHALL delete the id key of each drive that an account's file lists, and a delete that fails SHALL not fail the attach.

#### Scenario: A tool's keys kept through an attach
- **WHEN** the file of `acct-1` holds a tool's table `registered_repositories`, and the machine attaches to `acct-1` again
- **THEN** the file written holds that table as it was, after weir's own keys

#### Scenario: The files of a folder after an attach
- **WHEN** a machine with its own `host.toml` and the file of `acct-2` attaches to `acct-1`
- **THEN** the file of `acct-1` is new, and the other two hold the bytes that they held

### Requirement: Attaches at once take turns

weir SHALL hold an exclusive lock on the folder from the choice of the key until the file is written, and SHALL hold none while a person confirms a sign-in. It SHALL read the account's file again once it holds the lock.

#### Scenario: Two attaches at once
- **WHEN** two attaches to `acct-1`, each with a code of its own and a new key asked for, run at once in one folder
- **THEN** both are attached, and the key that the store keeps gives the host that the file names

### Requirement: The answer has one form for every front door

weir SHALL give the answer of the flow as one JSON object: `{"attached": …}` with `host`, `account`, `cloud`, `drives`, each its `id` and its `name` where it has one, and `file`, the path of the account's `host.toml`; or `{"refused": …}` with `words`, which say what failed. It SHALL give the exit of each: 0 for `attached`, and 1 for `refused`.

#### Scenario: The answer of an attached machine
- **WHEN** weir writes the answer of the host `hst-1` attached to `acct-1` at `https://cloud.example`, with the drive `d-1` named `atlas`, the drive `d-2` with no name and the file `/x/weir/accounts/acct-1/host.toml`
- **THEN** it is `{"attached":{"host":"hst-1","account":"acct-1","cloud":"https://cloud.example","drives":[{"id":"d-1","name":"atlas"},{"id":"d-2"}],"file":"/x/weir/accounts/acct-1/host.toml"}}`, and its exit is 0

#### Scenario: The answer of a refused attach
- **WHEN** weir writes the answer of an attach that the Worker refused as `lapsed`
- **THEN** it is an object of `refused` alone, whose `words` hold the refusal's words, and its exit is 1

### Requirement: No word of the flow holds a secret or names a product

No refusal, step, answer or debug form of the flow SHALL hold a byte of a key, a sign-in's secret, an attach code or its secret. Its words SHALL name no tool, no product and no command.

#### Scenario: The words of each refusal
- **WHEN** weir writes the words and the debug form of each refusal of the flow, and of its answer
- **THEN** none holds the attach code, its secret, the sign-in's secret or a key in any encoding
