//! The name of the program's build: the tree id of its files, its compiler
//! and its target. The paths are those of weir's component in
//! `.config/timber.toml`, all that a build of weir reads of the tree.

fn main() {
    weir_git_tree::stamp(
        "WEIR",
        &[
            "Cargo.lock",
            "Cargo.toml",
            "crates",
            "pack",
            "rust-toolchain.toml",
            ".prototools",
        ],
    );
}
