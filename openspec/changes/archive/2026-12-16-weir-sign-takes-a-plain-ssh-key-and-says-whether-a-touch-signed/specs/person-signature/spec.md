## RENAMED Requirements

- FROM: `### Requirement: Only a key of a security key's type signs at the machine`
- TO: `### Requirement: Only a security key or a plain ed25519 key signs at the machine`

## MODIFIED Requirements

### Requirement: Only a security key or a plain ed25519 key signs at the machine

Before any program runs, `weir-sign` SHALL read the key's public half from `<key>.pub` and SHALL refuse a key of any type but `sk-ssh-ed25519@openssh.com`, `sk-ecdsa-sha2-nistp256@openssh.com` and `ssh-ed25519`, naming its type and the three. It SHALL refuse a public half that cannot be read or is no OpenSSH public key, naming its path. A key of each of the three types SHALL sign through the same program, arguments and passphrase program.

#### Scenario: A key that is no security key, or no key
- **WHEN** a signer is asked for a key whose public half is `ecdsa-sha2-nistp256`, for a key with no public half, and for one whose public half is not an OpenSSH key
- **THEN** each is refused with its own words, the first naming `ecdsa-sha2-nistp256` and the three types, the others the path of the public half, and no program runs

#### Scenario: A plain key signs as a security key does
- **WHEN** a signer is asked for the key `<folder>/ada`, whose public half is `ssh-ed25519`, and its program writes that key's signature of an act in the namespace `example`
- **THEN** the program runs as `-Y sign -n example -f <folder>/ada`, reads the act whole on standard input, and the signer answers the signature that the program wrote

### Requirement: A signature is a person's only where it passes each check in order

`weir-sign` SHALL take a signature as a person's only where its key is of one of the three types, and the signature is an armored SSH signature, a security key's, a passkey's or a plain key's, in the caller's namespace, hashed with SHA-512, made by that key, of a passkey's form where it is a passkey's, verifying over the act, and with its user-presence flag set where its key is of a security key's type. It SHALL check in that order and SHALL refuse at the first that fails, saying why.

#### Scenario: Each refusal
- **WHEN** the check reads a signature of each wrong kind: one held to a key of another type, text that is no SSH signature, one in another namespace, one hashed with SHA-256, one by another key, one over another act, and one made with no one present, and a plain key's in another namespace, hashed with SHA-256, by another key and over another act
- **THEN** each is refused with its own words, naming the other key's type and the three types, the namespace found and the namespace asked, or the hash found, as its case gives, and each plain key's with the words of a security key's refusal of the same kind

#### Scenario: Every act in every namespace
- **WHEN** a security key of either type or a passkey, with its person present, or a plain key signs any act in any namespace
- **THEN** the check takes the signature over that act in that namespace, answering that a touch signed it where a security key or a passkey did and that no touch signed it where a plain key did, and refuses it over any other act and in any other namespace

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

### Requirement: A signature's form is the algorithm of the signature it wraps

`weir-sign` SHALL give the form of an armored SSH signature: a passkey's where the signature it wraps is of the algorithm `webauthn-sk-ecdsa-sha2-nistp256@openssh.com`, a security key's where it is of `sk-ssh-ed25519@openssh.com` or `sk-ecdsa-sha2-nistp256@openssh.com`, a plain key's where it is of `ssh-ed25519`, and none where it is of another algorithm or the text is no SSH signature.

#### Scenario: The form of each signature
- **WHEN** the form is asked of a signature by a security key of each type, of a passkey's signature, of a plain key's signature, of a plain `ecdsa-sha2-nistp256` key's signature, and of text that is no SSH signature
- **THEN** the first two are a security key's, the third is a passkey's, the fourth is a plain key's, and the last two have none

## ADDED Requirements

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
