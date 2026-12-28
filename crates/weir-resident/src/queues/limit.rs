//! How many acts of one sort run at one time. Only an act that names a
//! limit counts against one, as it uses something scarce: an agent, a run of
//! checks or a service that rations its calls
//! (weir-resident-gives-each-tool-its-queues-and-runs-its-acts).

use std::fmt;
use std::sync::Arc;

use tokio::sync::watch;

/// A limit on the acts that name it, shared by every queue that is given
/// it. Its clones are one limit.
#[derive(Clone)]
pub struct Limit(Arc<Shared>);

struct Shared {
    name: String,
    count: usize,
    held: watch::Sender<usize>,
}

impl fmt::Debug for Limit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Limit")
            .field("name", &self.0.name)
            .field("count", &self.0.count)
            .field("held", &self.held())
            .finish()
    }
}

impl Limit {
    /// The limit `name`, which gives a permit while fewer than `count` are
    /// held.
    pub fn new(name: impl Into<String>, count: usize) -> Limit {
        Limit(Arc::new(Shared {
            name: name.into(),
            count,
            held: watch::Sender::new(0),
        }))
    }

    /// The name by which an act names it.
    pub fn name(&self) -> &str {
        &self.0.name
    }

    /// How many permits of it are held, those past its count among them.
    pub fn held(&self) -> usize {
        *self.0.held.borrow()
    }

    /// A permit at once, past the count too, for what already runs as the
    /// tool starts, such as an agent that outlived the last process. No act
    /// gets a permit until fewer than the count are held.
    pub fn take(&self) -> Permit {
        self.0.held.send_modify(|held| *held += 1);
        Permit(self.clone())
    }

    /// A permit once fewer than the count are held.
    pub(crate) async fn permit(&self) -> Permit {
        let mut held = self.0.held.subscribe();
        loop {
            let taken = self.0.held.send_if_modified(|held| {
                let free = *held < self.0.count;
                *held += usize::from(free);
                free
            });
            if taken {
                return Permit(self.clone());
            }
            // The limit holds the sender, so the wait ends only at a room.
            let _ = held.wait_for(|held| *held < self.0.count).await;
        }
    }
}

/// One act's share of a [`Limit`], which its drop gives back.
#[derive(Debug)]
pub struct Permit(Limit);

impl Permit {
    /// The limit that it is of.
    pub fn limit(&self) -> &Limit {
        &self.0
    }
}

impl Drop for Permit {
    fn drop(&mut self) {
        self.0 .0.held.send_modify(|held| *held -= 1);
    }
}
