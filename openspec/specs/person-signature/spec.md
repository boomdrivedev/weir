# person-signature Specification

## Purpose
`weir-sign`: a person's act signed at the machine by `ssh-keygen` with their security key, and the check of that signature, in the namespace its caller gives, so each tool of the family signs and checks a person's act through one crate.

## Requirements

### Requirement: A person's act is signed by ssh-keygen in the caller's namespace

`weir-sign` SHALL sign a person's act only by running `ssh-keygen -Y sign -n <namespace> -f <key>`, where the namespace and the private key file are its caller's, with the act on standard input, and SHALL answer the signature that the program wrote on standard output. It SHALL wait on the program to its end before the call returns.

#### Scenario: The program, its arguments and its input
- **WHEN** a signer of the key `<folder>/ada` signs an act in the namespace `example`
- **THEN** it runs its program as `-Y sign -n example -f <folder>/ada`, the program reads the act whole on standard input, and the signer answers the signature that the program wrote

### Requirement: Only a security key or a plain ed25519 key signs at the machine

Before any program runs, `weir-sign` SHALL read the key's public half from `<key>.pub` and SHALL refuse a key of any type but `sk-ssh-ed25519@openssh.com`, `sk-ecdsa-sha2-nistp256@openssh.com` and `ssh-ed25519`, naming its type and the three. It SHALL refuse a public half that cannot be read or is no OpenSSH public key, naming its path. A key of each of the three types SHALL sign through the same program, arguments and passphrase program.

#### Scenario: A key that is no security key, or no key
- **WHEN** a signer is asked for a key whose public half is `ecdsa-sha2-nistp256`, for a key with no public half, and for one whose public half is not an OpenSSH key
- **THEN** each is refused with its own words, the first naming `ecdsa-sha2-nistp256` and the three types, the others the path of the public half, and no program runs

#### Scenario: A plain key signs as a security key does
- **WHEN** a signer is asked for the key `<folder>/ada`, whose public half is `ssh-ed25519`, and its program writes that key's signature of an act in the namespace `example`
- **THEN** the program runs as `-Y sign -n example -f <folder>/ada`, reads the act whole on standard input, and the signer answers the signature that the program wrote

### Requirement: The caller's passphrase program gives the key's passphrase

Where its caller names a program that gives the key's passphrase, `weir-sign` SHALL run `ssh-keygen` with `SSH_ASKPASS` set to that program and `SSH_ASKPASS_REQUIRE` set to `force`, and SHALL never read the passphrase. Where its caller names none, it SHALL set neither.

#### Scenario: With a passphrase program and with none
- **WHEN** a signer signs once with the passphrase program `<folder>/askpass` named, and once with none
- **THEN** the first run's program sees `SSH_ASKPASS=<folder>/askpass` and `SSH_ASKPASS_REQUIRE=force`, and the second sees each of the two as its caller's environment holds it

### Requirement: A program that did not sign is refused with its words

`weir-sign` SHALL refuse where the program cannot be run, ends with a failure, or writes a signature that is not text, naming the program and what it wrote on standard error. The program's standard error SHALL reach the caller's standard error as the program writes it, so that the person sees the key ask for its touch.

#### Scenario: A program that cannot run or fails
- **WHEN** a signer's program is a path where no program is, and when it is a program that writes `no key here` on standard error and ends with status 1
- **THEN** each is refused as not signed, naming the program, the second with its status and `no key here`

### Requirement: A signature is a person's only where it passes each check in order

`weir-sign` SHALL take a signature as a person's only where its key is of one of the three types, and the signature is an armored SSH signature, a security key's, a passkey's or a plain key's, in the caller's namespace, hashed with SHA-512, made by that key, of a passkey's form where it is a passkey's, verifying over the act, and with its user-presence flag set where its key is of a security key's type. It SHALL check in that order and SHALL refuse at the first that fails, saying why.

#### Scenario: Each refusal
- **WHEN** the check reads a signature of each wrong kind: one held to a key of another type, text that is no SSH signature, one in another namespace, one hashed with SHA-256, one by another key, one over another act, and one made with no one present, and a plain key's in another namespace, hashed with SHA-256, by another key and over another act
- **THEN** each is refused with its own words, naming the other key's type and the three types, the namespace found and the namespace asked, or the hash found, as its case gives, and each plain key's with the words of a security key's refusal of the same kind

#### Scenario: Every act in every namespace
- **WHEN** a security key of either type or a passkey, with its person present, or a plain key signs any act in any namespace
- **THEN** the check takes the signature over that act in that namespace, answering that a touch signed it where a security key or a passkey did and that no touch signed it where a plain key did, and refuses it over any other act and in any other namespace

### Requirement: The signer answers only a signature that the check takes

A signer of `weir-sign` SHALL hold the signature that its program wrote to the check, in the namespace that it was asked and against the key that it read, and SHALL answer the check's refusal in place of a signature that fails it.

#### Scenario: A signature made with no one present
- **WHEN** a signer's program writes a signature by its key over the act in its namespace, made with no one present
- **THEN** the signer refuses it as made with no one present and answers no signature

### Requirement: A key is named by its fingerprint and its line

`weir-sign` SHALL give the key that an armored SSH signature names, a security key's, a passkey's or a plain key's, a key's SHA-256 fingerprint in `ssh-keygen -l`'s form `SHA256:<base64>`, and a key as one OpenSSH line, its type and its key, with no comment.

#### Scenario: The key a signature names
- **WHEN** the key `<folder>/ada`, whose public half carries a comment, signs an act
- **THEN** the key the signature names is that key, its fingerprint begins `SHA256:` and is the one `ssh-key` gives, and its line is `<type> <base64>` with no comment

#### Scenario: The key a passkey's signature names
- **WHEN** a passkey signs an act, and when the text is no SSH signature
- **THEN** the key that the passkey's signature names is the passkey's key, with no comment, and the text names none

#### Scenario: The key a plain key's signature names
- **WHEN** a plain key signs an act
- **THEN** the key that its signature names is the plain key, with no comment, and its line is `ssh-ed25519 <base64>`

### Requirement: A passkey's signature passes OpenSSH's checks of its form

Where a signature is a passkey's, in OpenSSH's form `webauthn-sk-ecdsa-sha2-nistp256@openssh.com`, `weir-sign` SHALL refuse it, after its key's check and before its verification, where its flags say attested data, where its extension flag disagrees with its extensions, where its origin holds a quote, or where its client data does not begin with the type `webauthn.get`, the act's challenge and its origin, in that order. It SHALL verify the signature with either s.

#### Scenario: Each refusal of a passkey's signature
- **WHEN** the check reads a passkey's signature of each wrong kind: one with bytes after its last field, one in another namespace, one hashed with SHA-256, one by another key, one whose flags say attested data, one whose extension flag is set with no extensions, one whose origin holds a quote, one whose client data names another type, the challenge of another act or another origin, one whose client data changed after it was signed, and one made with no one present
- **THEN** each is refused with its own words, the passkey's own four checks each with words of its own, and every other with the words of the security key's refusal of the same kind

#### Scenario: A signature whose s is above half the curve's order
- **WHEN** a passkey's signature of an act is written again with its ECDSA s replaced by the curve's order less s
- **THEN** the check takes both signatures over that act

### Requirement: A signature's form is the algorithm of the signature it wraps

`weir-sign` SHALL give the form of an armored SSH signature: a passkey's where the signature it wraps is of the algorithm `webauthn-sk-ecdsa-sha2-nistp256@openssh.com`, a security key's where it is of `sk-ssh-ed25519@openssh.com` or `sk-ecdsa-sha2-nistp256@openssh.com`, a plain key's where it is of `ssh-ed25519`, and none where it is of another algorithm or the text is no SSH signature.

#### Scenario: The form of each signature
- **WHEN** the form is asked of a signature by a security key of each type, of a passkey's signature, of a plain key's signature, of a plain `ecdsa-sha2-nistp256` key's signature, and of text that is no SSH signature
- **THEN** the first two are a security key's, the third is a passkey's, the fourth is a plain key's, and the last two have none

### Requirement: A passkey signs the act's signed data as its challenge

`weir-sign` SHALL give the data that a passkey signs for an act in a namespace, whose base64url with no padding is the challenge of the passkey's client data: the signed data that PROTOCOL.sshsig writes for the act in that namespace with SHA-512.

#### Scenario: The challenge of an act
- **WHEN** the data that a passkey signs is asked for an act in the namespace `example`
- **THEN** it is the signed data that PROTOCOL.sshsig gives for that act in `example` with SHA-512, and a passkey's signature whose client data names its base64url as the challenge is taken over that act in `example`

### Requirement: The check answers whether a touch signed the act

With each signature that its check takes, `weir-sign` SHALL answer whether a touch signed the act: yes where the key that the signature is held to is of a security key's type, a passkey's among them, whose signature carries its user-presence flag, and no where that key is `ssh-ed25519`. It SHALL read the answer from that key's type alone, never from the signature, and its check of a key's type SHALL give the same answer for a key before it signs.

#### Scenario: Whether a touch signed each signature
- **WHEN** the check takes a signature of an act by a security key of each type, by a passkey and by a plain key
- **THEN** it answers that a touch signed each of the first three, and that no touch signed the last

#### Scenario: The answer for a key before it signs
- **WHEN** the check of a key's type is asked of a key of each security key's type and of an `ssh-ed25519` key
- **THEN** it answers that a touch signs with each of the first two, and that no touch signs with the third

#### Scenario: A security key's signature never passes as a plain key's
- **WHEN** the check reads a security key's signature made with no one present, a plain key's signature held to the security key whose ed25519 point is the plain key's, and that security key's signature held to the plain key
- **THEN** the first is refused as made with no one present and the other two as by another key, and none is answered as signed with no touch

### Requirement: weir-sign's software keys sign for other crates' tests

weir-sign SHALL give the software keys of its own tests behind its feature `soft` alone: security keys of both types, passkeys and plain keys, each made from a seed and signing as OpenSSH writes a signature. A signature that one makes with its person present SHALL pass weir's check of a person's signature.

#### Scenario: A software key's signature taken by the check
- **WHEN** a test signs an act in `timber-key` with the feature's `sk-ecdsa-sha2-nistp256` key of seed 1, its person present
- **THEN** weir's check takes the signature under that key, and answers that a touch signed it
