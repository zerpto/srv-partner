/// What was done to a contact or a bank account.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChildChange {
    Added,
    Updated,
    Removed,
}

impl ChildChange {
    /// The `change` field of the event.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Added => "added",
            Self::Updated => "updated",
            Self::Removed => "removed",
        }
    }
}
