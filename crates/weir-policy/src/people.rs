//! The people list and the join of attendees and speakers from it
//! (weir-policy-alone-reads-the-facts-the-people-list-and-the-policy).
//!
//! The list is read from `[about]`, `[[person]]` and `[[org]]` of a host's
//! settings document, whose other tables are its host's and are left alone,
//! but for `gates`, which is refused.
//! A field the profile does not name is refused naming it, as a policy's is
//! (weir-policy-holds-the-facts-and-the-policy-and-a-rules-move-is-formed-at-the-tip-its-write-lands-on).

use std::fmt;

use toml::{Table, Value as Toml};

use crate::fact::{Facts, Value};

/// The people list: what a reader's `about` picks from, the persons
/// and the orgs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct People {
    /// What a reader's `about` picks from.
    pub about: About,
    /// The persons, in the order given.
    pub persons: Vec<Person>,
    /// The orgs, in the order given.
    pub orgs: Vec<Org>,
}

/// What a reader's `about` picks from: `[about]`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct About {
    /// The teams, empty where none are given.
    pub teams: Vec<String>,
    /// The repositories, empty where none are given.
    pub repositories: Vec<String>,
}

/// One `[[person]]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Person {
    /// Their name, which a joined `name` gives.
    pub name: String,
    /// Their addresses, which an attendee joins by.
    pub addresses: Vec<String>,
    /// The names a transcript may give them, which a speaker joins by.
    pub names: Vec<String>,
    /// Their role, where one is given.
    pub role: Option<String>,
    /// Their teams.
    pub teams: Vec<String>,
}

/// One `[[org]]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Org {
    /// Its name, which a joined `org` gives.
    pub name: String,
    /// The domains of its addresses.
    pub domains: Vec<String>,
    /// Whether it is a client, false where it does not say.
    pub client: bool,
}

/// Why a people list or a policy was refused, naming the field by its path
/// counting from 0, as `person[0].name` or `rules[1].match.all[0].level`
/// (weir-policy-holds-the-facts-and-the-policy-and-a-rules-move-is-formed-at-the-tip-its-write-lands-on),
/// or naming none where the document is not TOML.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SettingsError {
    /// The field refused, none where the document is not TOML.
    pub field: Option<String>,
    /// Why.
    pub reason: String,
}

impl SettingsError {
    pub(crate) fn new(field: impl Into<String>, reason: impl Into<String>) -> SettingsError {
        SettingsError {
            field: Some(field.into()),
            reason: reason.into(),
        }
    }
}

impl fmt::Display for SettingsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.field {
            Some(field) => write!(f, "`{field}` {}", self.reason),
            None => f.write_str(&self.reason),
        }
    }
}

impl std::error::Error for SettingsError {}

impl People {
    /// Reads the people list from a settings document
    /// (weir-policy-alone-reads-the-facts-the-people-list-and-the-policy): its
    /// `[about]`, `[[person]]` and `[[org]]`, each field checked and every
    /// other taking its default
    /// (weir-policy-holds-the-facts-and-the-policy-and-a-rules-move-is-formed-at-the-tip-its-write-lands-on).
    pub fn read(settings: &str) -> Result<People, SettingsError> {
        let document = document(settings)?;
        let about = match document.get("about") {
            None => About::default(),
            Some(Toml::Table(about)) => {
                unnamed(about, &["teams", "repositories"], "about")?;
                About {
                    teams: strings(about, "teams", "about")?,
                    repositories: strings(about, "repositories", "about")?,
                }
            }
            Some(_) => return Err(SettingsError::new("about", "is not a table")),
        };
        let persons = tables(&document, "person")?
            .into_iter()
            .map(|(at, person)| {
                unnamed(
                    person,
                    &["name", "addresses", "names", "role", "teams"],
                    &at,
                )?;
                Ok(Person {
                    name: required_text(person, "name", &at)?,
                    addresses: strings(person, "addresses", &at)?,
                    names: strings(person, "names", &at)?,
                    role: text(person, "role", &at)?,
                    teams: strings(person, "teams", &at)?,
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        let orgs = tables(&document, "org")?
            .into_iter()
            .map(|(at, org)| {
                unnamed(org, &["name", "domains", "client"], &at)?;
                Ok(Org {
                    name: required_text(org, "name", &at)?,
                    domains: strings(org, "domains", &at)?,
                    client: flag(org, "client", &at)?,
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(People {
            about,
            persons,
            orgs,
        })
    }
}

impl People {
    /// The joined facts of a capture's stated facts and a signal's read
    /// facts, written in no record
    /// (a-fact-is-a-name-with-values-of-one-of-three-sorts): each stated `attendee`
    /// that is an address joins the person whose addresses hold it and the
    /// org whose domains hold its domain, and each read `speaker` the person
    /// whose names hold it and the orgs of that person's addresses. An
    /// address or a name two persons hold joins neither, a domain two orgs
    /// hold neither, and each is compared with its case evened
    /// (weir-policy-holds-the-facts-and-the-policy-and-a-rules-move-is-formed-at-the-tip-its-write-lands-on).
    /// Values are listed in the order of the attendees or speakers they come
    /// from.
    pub fn join(&self, stated: &Facts, read: &Facts) -> Facts {
        let mut joined = Facts::new();
        for given in texts(stated, "attendee") {
            let Some(domain) = domain(given) else {
                continue;
            };
            let person = only(self.persons.iter().filter(|person| {
                person
                    .addresses
                    .iter()
                    .any(|held| even(held) == even(given))
            }));
            if let Some(person) = person {
                give_person(&mut joined, "attendee", person);
            }
            if let Some(org) = self.org_of(domain) {
                give_org(&mut joined, "attendee", org);
            }
        }
        for given in texts(read, "speaker") {
            let person = only(
                self.persons
                    .iter()
                    .filter(|person| person.names.iter().any(|held| even(held) == even(given))),
            );
            let Some(person) = person else {
                continue;
            };
            give_person(&mut joined, "speaker", person);
            let mut orgs: Vec<&Org> = Vec::new();
            for org in person
                .addresses
                .iter()
                .filter_map(|address| domain(address))
                .filter_map(|domain| self.org_of(domain))
            {
                if !orgs.iter().any(|held| std::ptr::eq(*held, org)) {
                    orgs.push(org);
                }
            }
            for org in orgs {
                give_org(&mut joined, "speaker", org);
            }
        }
        joined
    }

    /// The one org whose domains hold `domain`, none where none or several
    /// do.
    fn org_of(&self, domain: &str) -> Option<&Org> {
        only(
            self.orgs
                .iter()
                .filter(|org| org.domains.iter().any(|held| even(held) == even(domain))),
        )
    }
}

/// The text values of the fact `name`.
fn texts<'a>(facts: &'a Facts, name: &str) -> impl Iterator<Item = &'a str> {
    facts
        .get(name)
        .unwrap_or_default()
        .iter()
        .filter_map(|value| match value {
            Value::Text(text) => Some(text.as_str()),
            _ => None,
        })
}

/// The domain of an address: one `@` with text on each side and no blank
/// (weir-policy-holds-the-facts-and-the-policy-and-a-rules-move-is-formed-at-the-tip-its-write-lands-on).
fn domain(address: &str) -> Option<&str> {
    let (local, domain) = address.split_once('@')?;
    let shaped = !local.is_empty()
        && !domain.is_empty()
        && !domain.contains('@')
        && !address.chars().any(char::is_whitespace);
    shaped.then_some(domain)
}

/// A text with its case evened, so `Dana@Acme.com` is `dana@acme.com`.
fn even(text: &str) -> String {
    text.to_lowercase()
}

/// The one item `found` holds, none where it holds none or several
/// (a-fact-is-a-name-with-values-of-one-of-three-sorts).
fn only<T>(mut found: impl Iterator<Item = T>) -> Option<T> {
    let first = found.next()?;
    found.next().is_none().then_some(first)
}

/// A joined person's facts: `<whom>.name`, `<whom>.role` where it has one,
/// and `<whom>.teams`, each team a value.
fn give_person(joined: &mut Facts, whom: &str, person: &Person) {
    joined.push(&format!("{whom}.name"), Value::Text(person.name.clone()));
    if let Some(role) = &person.role {
        joined.push(&format!("{whom}.role"), Value::Text(role.clone()));
    }
    for team in &person.teams {
        joined.push(&format!("{whom}.teams"), Value::Text(team.clone()));
    }
}

/// A joined org's facts: `<whom>.org`, its name, and `<whom>.client`.
fn give_org(joined: &mut Facts, whom: &str, org: &Org) {
    joined.push(&format!("{whom}.org"), Value::Text(org.name.clone()));
    joined.push(&format!("{whom}.client"), Value::Bool(org.client));
}

/// The settings document `settings` is, or why it is refused: it is not
/// TOML, or it holds `gates`, which an inbox's settings do not have. Any
/// other table that this crate does not read is its host's to check
/// (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).
pub(crate) fn document(settings: &str) -> Result<Table, SettingsError> {
    let document = settings.parse::<Table>().map_err(|error| SettingsError {
        field: None,
        reason: format!("the settings are not TOML: {error}"),
    })?;
    if document.contains_key("gates") {
        return Err(SettingsError::new("gates", "is not a key here"));
    }
    Ok(document)
}

/// The path of the field `name` of the table at `at`, the name in quotes
/// where TOML quotes it.
pub(crate) fn path(at: &str, name: &str) -> String {
    let name = key(name);
    if at.is_empty() {
        name
    } else {
        format!("{at}.{name}")
    }
}

/// `name` as TOML writes a key: bare where it is letters, digits, `_` and
/// `-`, and in quotes otherwise.
pub(crate) fn key(name: &str) -> String {
    let bare = !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    if bare {
        name.to_string()
    } else {
        quoted(name)
    }
}

/// `text` as a TOML string on one line. Each escape that JSON writes is
/// TOML's too, and TOML escapes one character more, the delete character.
pub(crate) fn quoted(text: &str) -> String {
    serde_json::Value::from(text)
        .to_string()
        .replace('\u{7f}', "\\u007F")
}

/// The one of `words` closest to `written`, none where none is close: at
/// most one edit for each three letters written, and at least one. An edit
/// adds, drops or changes a letter, or swaps two neighbours, and of two as
/// close the first is given. weir-kinds suggests a kind's key by it too
/// (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused,
/// a-rule-two-tools-apply-has-one-owner).
pub fn closest<'a>(written: &str, words: impl IntoIterator<Item = &'a str>) -> Option<&'a str> {
    let most = (written.chars().count() / 3).max(1);
    words
        .into_iter()
        .map(|word| (strsim::osa_distance(written, word), word))
        .filter(|(edits, _)| *edits <= most)
        .min_by_key(|(edits, _)| *edits)
        .map(|(_, word)| word)
}

/// Each table of the array of tables `name`, with its path, none where it
/// is left out.
pub(crate) fn tables<'a>(
    document: &'a Table,
    name: &str,
) -> Result<Vec<(String, &'a Table)>, SettingsError> {
    let Some(value) = document.get(name) else {
        return Ok(Vec::new());
    };
    let Toml::Array(items) = value else {
        return Err(SettingsError::new(name, "is not an array of tables"));
    };
    items
        .iter()
        .enumerate()
        .map(|(n, item)| {
            let at = format!("{name}[{n}]");
            match item {
                Toml::Table(table) => Ok((at, table)),
                _ => Err(SettingsError::new(at, "is not a table")),
            }
        })
        .collect()
}

/// Refuses the first key of `table` the profile does not name, with the
/// closest that it does, where one is close
/// (a-settings-file-with-a-key-that-its-tool-does-not-know-is-refused).
pub(crate) fn unnamed(table: &Table, named: &[&str], at: &str) -> Result<(), SettingsError> {
    match table.keys().find(|key| !named.contains(&key.as_str())) {
        Some(key) => Err(SettingsError::new(
            path(at, key),
            match closest(key, named.iter().copied()) {
                Some(word) => format!("is not a key here: write `{word}`"),
                None => "is not a key here".to_string(),
            },
        )),
        None => Ok(()),
    }
}

/// A text, none where it is left out.
pub(crate) fn text(table: &Table, name: &str, at: &str) -> Result<Option<String>, SettingsError> {
    match table.get(name) {
        None => Ok(None),
        Some(Toml::String(text)) => Ok(Some(text.clone())),
        Some(_) => Err(SettingsError::new(path(at, name), "is not a text")),
    }
}

/// A text that must be given.
pub(crate) fn required_text(table: &Table, name: &str, at: &str) -> Result<String, SettingsError> {
    text(table, name, at)?.ok_or_else(|| SettingsError::new(path(at, name), "is missing"))
}

/// A list of texts, empty where it is left out.
fn strings(table: &Table, name: &str, at: &str) -> Result<Vec<String>, SettingsError> {
    let Some(value) = table.get(name) else {
        return Ok(Vec::new());
    };
    let field = path(at, name);
    let Toml::Array(items) = value else {
        return Err(SettingsError::new(field, "is not a list of texts"));
    };
    items
        .iter()
        .enumerate()
        .map(|(n, item)| match item {
            Toml::String(text) => Ok(text.clone()),
            _ => Err(SettingsError::new(format!("{field}[{n}]"), "is not a text")),
        })
        .collect()
}

/// True or false, false where it is left out.
fn flag(table: &Table, name: &str, at: &str) -> Result<bool, SettingsError> {
    match table.get(name) {
        None => Ok(false),
        Some(Toml::Boolean(flag)) => Ok(*flag),
        Some(_) => Err(SettingsError::new(path(at, name), "is not true or false")),
    }
}
