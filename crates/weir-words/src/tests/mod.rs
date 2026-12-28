//! The crate's unit tests. Each token in them is made up and is joined from
//! two pieces, so that no scanner reads it as a real one
//! (no-credential-in-the-repository).

mod clean;
mod find;
mod manifest;
mod names;
mod repository;
mod work;

/// A token as an issuer would write it: `prefix` and 24 characters.
fn token(prefix: &str) -> String {
    format!("{prefix}{}", "a1b2c3d4e5f6g7h8i9j0k1l2")
}

/// A mixed run of 40 characters.
fn mixed() -> String {
    format!("{}{}", "Ab1Cd2Ef3Gh4Ij5Kl6Mn", "7Op8Qr9St0Uv1Wx2Yz3A")
}

/// The block of a private key of `kind`, with its end line where `ended`.
fn private_key(kind: &str, ended: bool) -> String {
    let dashes = "-----";
    let end = if ended {
        format!("\n{dashes}END {kind}PRIVATE KEY{dashes}")
    } else {
        String::new()
    };
    format!("{dashes}BEGIN {kind}PRIVATE KEY{dashes}\nMIIBOgIBAAJB\n/etc{end}")
}

/// The block of an OpenPGP private key, whose lines are too short for a mixed
/// run.
fn pgp_key() -> String {
    let dashes = "-----";
    let line = |of: &str| format!("{dashes}{of} PGP PRIVATE KEY BLOCK{dashes}");
    format!(
        "{}\n\nlQdGBF8x/Ab1Cd2\n=a1B2\n{}",
        line("BEGIN"),
        line("END")
    )
}

/// A JSON web token.
fn web_token() -> String {
    format!("{}{}", "eyJhbGciOiJIUzI1NiJ9", ".eyJzdWIiOiIxIn0.c2ln")
}
