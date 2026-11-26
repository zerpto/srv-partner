use uuid::Uuid;

/// What happened to a business partner. Archiving and restoring have their own
/// events: `Updated` is never sent for them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartnerEvent {
    Created,
    Updated,
    Archived,
    Restored {
        /// The user who restored it; `None` when no user did.
        actor_id: Option<Uuid>,
    },
}

impl PartnerEvent {
    /// The last part of the subject and of the envelope `type`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Created => "created",
            Self::Updated => "updated",
            Self::Archived => "archived",
            Self::Restored { .. } => "restored",
        }
    }
}
