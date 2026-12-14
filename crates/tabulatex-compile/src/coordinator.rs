use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use tokio::sync::Mutex;

use crate::engine::{
    compile_project, CompileError, CompileOptions, CompileProgress, CompileResult,
};

/// Handle identifying a scheduled Compile request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CompileJobHandle {
    pub generation: u64,
}

/// Serializes Compile runs so a new request supersedes stale pending work and queues cleanly
/// behind an active Compile instead of running two Tectonic sessions concurrently.
#[derive(Default)]
pub struct CompileCoordinator {
    generation: Arc<AtomicU64>,
    run_lock: Arc<Mutex<()>>,
}

impl CompileCoordinator {
    pub fn new() -> Self {
        Self::default()
    }

    /// Increment the generation counter, signalling that any queued older request is superseded.
    pub fn next_generation(&self) -> CompileJobHandle {
        let gen = self.generation.fetch_add(1, Ordering::SeqCst) + 1;
        CompileJobHandle { generation: gen }
    }

    pub fn current_generation(&self) -> u64 {
        self.generation.load(Ordering::SeqCst)
    }

    /// Queue a Compile behind any active Compile. If a newer request arrives before this one
    /// acquires the lock, returns `Ok(None)` so superseded compiles are skipped.
    pub async fn run_or_supersede(
        &self,
        options: CompileOptions,
        on_progress: Option<Arc<dyn Fn(CompileProgress) + Send + Sync>>,
    ) -> Result<Option<(CompileJobHandle, CompileResult)>, CompileError> {
        let handle = self.next_generation();
        let _guard = self.run_lock.lock().await;

        if self.current_generation() != handle.generation {
            return Ok(None);
        }

        let result = tokio::task::spawn_blocking(move || compile_project(&options, on_progress))
            .await
            .map_err(|e| CompileError::Engine(format!("compile worker panicked: {e}")))??;

        Ok(Some((handle, result)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generation_increments_monotonically() {
        let coord = CompileCoordinator::new();
        assert_eq!(coord.current_generation(), 0);
        assert_eq!(coord.next_generation().generation, 1);
        assert_eq!(coord.next_generation().generation, 2);
        assert_eq!(coord.current_generation(), 2);
    }
}
