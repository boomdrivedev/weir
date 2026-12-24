//! `weir attachments copy --from <folder>`: copies the `host.toml` files of
//! another folder, with their keys, into the folder of the host's, which a
//! person runs once on a machine that was attached before its tools read
//! that folder (a-hosts-attachment-lies-in-flumes-configuration-folder).
//! weir-attach makes the copy; this reads the command's environment, gives
//! it the host's credential store, and prints a line for each file. Each
//! read of a host's key runs as a child of weir-resident's
//! (each-process-a-tool-starts-goes-through-weir-residents-child-call),
//! whose records lie in a scratch folder that is removed as the run ends.
//! It prints no byte of a key (no-record-of-weirs-holds-a-secret).

use std::io::Write;
use std::path::Path;
use std::sync::Arc;

use weir_attach::{
    copy_attachments, credential_store, id_key_store, CopyEnd, HostFolder, IdKeyStore, KeyStore,
};
use weir_bounded::Halt;
use weir_resident::children::Children;
use weir_resident::tasks::{runtime, Tasks, DROPS_WITHIN};

use crate::{failed, print, set_options, Exit};

/// The command's name in what it writes.
const COMMAND: &str = "attachments copy";

/// The most threads that the run's blocking calls take: the copy asks its
/// store for one key at a time.
const BLOCKING: usize = 1;

/// The most children that the run has at one time, for the same reason.
const CHILDREN: usize = 1;

/// Runs the command with `args`, on the host's credential store, into the
/// folder that `XDG_CONFIG_HOME` and `HOME` give. A line for each file on
/// `out`, exit 0 where each was copied or stands, and 1 where any was not,
/// or, with why on `err`, where the copy could not begin.
pub fn copy(args: &[&str], out: &mut dyn Write, err: &mut dyn Write) -> Exit {
    let Some(from) = folder_given(args) else {
        return Exit::Usage;
    };
    match copy_on_this_host(&from, out, err) {
        Ok(exit) => exit,
        Err(why) => failed(COMMAND, &why, err),
    }
}

/// The folder that `args` give after `--from`, given once, an absolute
/// path, or `None` for a usage error.
pub fn folder_given(args: &[&str]) -> Option<HostFolder> {
    let (values, _) = set_options(args, &["--from"], false)?;
    HostFolder::at(Path::new(values[0]?)).ok()
}

/// Copies `from` into this host's folder, through its credential store.
fn copy_on_this_host(
    from: &HostFolder,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<Exit, String> {
    let to = HostFolder::of(
        std::env::var_os("XDG_CONFIG_HOME").as_deref(),
        std::env::var_os("HOME").as_deref(),
    )
    .map_err(|error| error.to_string())?;
    let state = tempfile::Builder::new()
        .prefix("weir-attachments.")
        .tempdir()
        .map_err(|error| format!("no temporary folder for the run: {error}"))?;
    let runtime =
        runtime(BLOCKING).map_err(|error| format!("the run's runtime did not start: {error}"))?;
    runtime.block_on(async {
        let tasks = Tasks::new();
        let children = Children::own(state.path(), &tasks, CHILDREN)
            .await
            .map_err(|error| format!("the run can start no child: {error}"))?;
        let keys = credential_store(Arc::new(children), &Halt::default())
            .await
            .map_err(|error| error.to_string())?;
        let id_keys = id_key_store().map_err(|error| error.to_string())?;
        let exit = copy_through(from, &to, keys.as_ref(), id_keys.as_ref(), out, err).await;
        // Each file is answered by now, and a child that is left is killed
        // as the runtime drops.
        let _ = tasks.stop(DROPS_WITHIN).await;
        Ok(exit)
    })
}

/// Copies `from` into `to` through the two stores, and prints the line of
/// each file.
pub async fn copy_through(
    from: &HostFolder,
    to: &HostFolder,
    keys: &dyn KeyStore,
    id_keys: &dyn IdKeyStore,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Exit {
    let copies = match copy_attachments(from, to, keys, id_keys, &Halt::default()).await {
        Ok(copies) => copies,
        Err(refused) => return failed(COMMAND, &refused.to_string(), err),
    };
    if copies.is_empty() {
        let from = from.path().display();
        let _ = writeln!(err, "weir {COMMAND}: {from} holds no host.toml to copy");
    }
    let printed = print(COMMAND, copies.iter().map(ToString::to_string), out, err);
    let every = copies
        .iter()
        .all(|copy| !matches!(copy.end, CopyEnd::NotCopied(_)));
    if every {
        printed
    } else {
        Exit::Failed
    }
}
