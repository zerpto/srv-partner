use std::collections::HashSet;

use tonic::Status;
use uuid::Uuid;

use super::parse_id::parse_id;

/// The most ids one batch request may ask about.
pub const MAX_BATCH_IDS: usize = 100;

/// The ids of a batch request, read once each.
#[derive(Debug, Default)]
pub struct BatchIds {
    /// Each valid id once: the UUID and the text as it was sent first.
    pub valid: Vec<(Uuid, String)>,
    /// Ids that are not plain UUIDs (a prefixed API id included) can name no
    /// record: each is answered once, as not found.
    pub malformed: Vec<String>,
}

impl BatchIds {
    /// Reads `raw`, dropping duplicates (answered once).
    ///
    /// # Errors
    ///
    /// `INVALID_ARGUMENT` for more than [`MAX_BATCH_IDS`] ids, duplicates
    /// counted.
    pub fn parse(raw: &[String]) -> Result<Self, Status> {
        if raw.len() > MAX_BATCH_IDS {
            return Err(Status::invalid_argument(
                "at most 100 ids can be asked at once",
            ));
        }
        let mut seen = HashSet::new();
        let mut seen_malformed = HashSet::new();
        let mut ids = Self::default();
        for text in raw {
            match parse_id(text) {
                Some(id) if seen.insert(id) => ids.valid.push((id, text.clone())),
                None if seen_malformed.insert(text.clone()) => ids.malformed.push(text.clone()),
                Some(_) | None => {}
            }
        }
        Ok(ids)
    }

    /// The valid ids as UUIDs.
    #[must_use]
    pub fn uuids(&self) -> Vec<Uuid> {
        self.valid.iter().map(|(id, _)| *id).collect()
    }

    /// The ids asked about that were not among `found`, as they were sent:
    /// the unknown ones, then the malformed ones.
    #[must_use]
    pub fn not_found(&self, found: &HashSet<Uuid>) -> Vec<String> {
        self.valid
            .iter()
            .filter(|(id, _)| !found.contains(id))
            .map(|(_, text)| text.clone())
            .chain(self.malformed.iter().cloned())
            .collect()
    }
}
