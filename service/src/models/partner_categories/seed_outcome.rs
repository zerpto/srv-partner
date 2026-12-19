/// What `Model::seed_defaults` did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeedOutcome {
    /// The marker was written. `added` categories were inserted; `skipped` already existed with
    /// the same kind and name (ignoring case).
    Seeded { added: usize, skipped: usize },
    /// The tenant's marker exists already (a replayed or concurrent event, or an earlier run).
    AlreadySeeded,
}
