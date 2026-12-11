//! When the levels of a custom mesh are built (#126, step 3).
//!
//! A build simplifies the whole mesh (about half a microsecond per source
//! triangle on the CI runners), so building every new mesh inside its
//! first staging would freeze the frame a heavy mesh appears in. Builds
//! instead run inline only while a frame's budget of source indices
//! ([`INLINE_INDICES`]) lasts; a larger one runs on a background thread
//! (at most [`MAX_BACKGROUND`] at a time), and its entries draw level 0
//! until the levels are ready. Where no thread can be spawned
//! (`wasm32-unknown-unknown`), the first over-budget build of a frame runs
//! inline and the others wait for later frames.

use std::collections::HashMap;
use std::sync::Arc;
use std::thread::JoinHandle;

use super::{ContentKey, CustomLods};
use crate::extraction::{CustomLod, CustomMeshEntry};
use crate::mesh::Vertex;

/// Source indices built inline per staging frame: about 16k triangles,
/// a few milliseconds of simplification.
pub(super) const INLINE_INDICES: usize = 49_152;

/// Background builds running at once.
const MAX_BACKGROUND: usize = 2;

/// What a build reads: an entry's shared contents.
#[derive(Clone)]
struct Input {
    vertices: Arc<[Vertex]>,
    indices: Arc<[u32]>,
    lod: CustomLod,
}

impl Input {
    fn of(entry: &CustomMeshEntry) -> Self {
        Self {
            vertices: Arc::clone(&entry.vertices),
            indices: Arc::clone(&entry.indices),
            lod: entry.lod.clone(),
        }
    }

    fn build(&self) -> CustomLods {
        CustomLods::of(&self.vertices, &self.indices, &self.lod)
    }
}

/// A background build and the last staging frame that asked for it.
struct Pending {
    job: JoinHandle<CustomLods>,
    input: Input,
    seen: u64,
}

/// The level builds of one cache: the inline budget of the current frame
/// and the background builds in flight, by contents.
#[derive(Default)]
pub(super) struct Builds {
    pending: HashMap<ContentKey, Pending>,
    /// Staging frame [`Self::spent`] counts for.
    frame: u64,
    /// Source indices built inline in [`Self::frame`].
    spent: usize,
    /// A spawn failed: no background builds on this platform.
    inline_only: bool,
}

impl Builds {
    /// The levels of `entry` (contents `key`) in staging frame `frame`, or
    /// `None` while they are not ready: built inline within the frame's
    /// budget, else started or polled on a background thread (see the
    /// module docs).
    pub(super) fn request(
        &mut self,
        frame: u64,
        key: ContentKey,
        entry: &CustomMeshEntry,
    ) -> Option<CustomLods> {
        if self.frame != frame {
            self.frame = frame;
            self.spent = 0;
        }
        if let Some(pending) = self.pending.get_mut(&key) {
            pending.seen = frame;
            return self.finish(key);
        }
        let size = entry.indices.len();
        if self.spent + size <= INLINE_INDICES {
            self.spent += size;
            return Some(Input::of(entry).build());
        }
        if !self.inline_only && self.pending.len() >= MAX_BACKGROUND {
            return None;
        }
        let input = Input::of(entry);
        if !self.inline_only {
            match spawn(input.clone()) {
                Some(job) => {
                    let seen = frame;
                    self.pending.insert(key, Pending { job, input, seen });
                    return None;
                }
                None => self.inline_only = true,
            }
        }
        (self.spent == 0).then(|| {
            self.spent = size;
            input.build()
        })
    }

    /// The levels of the background build of `key` once it finished; a
    /// build that panicked yields the source alone (no levels).
    fn finish(&mut self, key: ContentKey) -> Option<CustomLods> {
        if !self.pending.get(&key)?.job.is_finished() {
            return None;
        }
        let Pending { job, input, .. } = self.pending.remove(&key)?;
        Some(
            job.join()
                .unwrap_or_else(|_| CustomLods::unleveled(&input.vertices, &input.indices)),
        )
    }

    /// Forgets the background builds no entry asked for in staging frame
    /// `frame` (a running thread finishes into nothing).
    pub(super) fn end_frame(&mut self, frame: u64) {
        self.pending.retain(|_, pending| pending.seen == frame);
    }

    /// Background builds in flight (tests).
    #[cfg(test)]
    pub(super) fn in_flight(&self) -> usize {
        self.pending.len()
    }
}

/// Starts building `input` on a thread of its own; `None` where threads
/// cannot be spawned.
fn spawn(input: Input) -> Option<JoinHandle<CustomLods>> {
    std::thread::Builder::new()
        .name("ornis-mesh-lod".into())
        .spawn(move || input.build())
        .ok()
}
