//! A kit runs its test on a paused clock, with a scratch state folder that
//! goes with it, a store that never syncs, the scripted child call, and a
//! limit on the system's clock (resident-test-kit).

use std::time::Duration;

use time::OffsetDateTime;

use crate::kit::{self, Setup};

mod base {
    use super::*;

    #[test]
    fn an_hour_passes_at_once() {
        kit::run(Setup::default(), |kit| async move {
            tokio::time::sleep(Duration::from_secs(60 * 60)).await;
            assert_eq!(
                kit.clock().now(),
                OffsetDateTime::from_unix_timestamp(1_767_225_600 + 60 * 60).unwrap()
            );
        });
    }

    #[test]
    fn the_state_folder_goes_with_the_kit() {
        let folder = kit::run(Setup::default(), |kit| async move {
            let file = kit.state().join("written");
            std::fs::write(&file, "a test's file").unwrap();
            assert_eq!(std::fs::read_to_string(&file).unwrap(), "a test's file");
            kit.state().to_path_buf()
        });
        assert!(!folder.exists(), "{} is still there", folder.display());
    }
}

mod store {
    use super::*;
    use crate::store::LOCAL;
    use crate::sync::Backend;
    use crate::tests::{test_store, written};

    #[test]
    fn opens_a_store_that_never_syncs() {
        kit::run(Setup::default(), |kit| async move {
            let store = kit.store(test_store()).await;
            assert_eq!(store.id(), format!("{}_{LOCAL}", kit::STORE));
            assert!(
                matches!(store.backend(), Backend::None),
                "{:?}",
                store.backend()
            );
            store
                .commit(vec![written("note-00000001", "Milk.")])
                .await
                .unwrap();
            let rows = store
                .store()
                .unwrap()
                .query_raw(
                    r#"select "text" from "notes" where "id" = 'note-00000001'"#,
                    &[],
                )
                .unwrap();
            assert_eq!(rows[0]["text"], "Milk.");
            assert!(store.folder().starts_with(kit.state()));
        });
    }
}
