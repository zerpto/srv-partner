use loco_rs::prelude::*;
use sea_orm::SqlErr;

use super::CategoryError;
use crate::models::{_entities::partner_categories::Model, business_partners::PartnerKind};

impl Model {
    /// Renames the category. Its kind never changes.
    ///
    /// # Errors
    ///
    /// `Ok(Err(..))` says why the name was refused; the outer error is a failed
    /// query.
    pub async fn rename(
        self,
        db: &DatabaseConnection,
        name: String,
    ) -> ModelResult<std::result::Result<Self, CategoryError>> {
        if name == self.name {
            return Ok(Ok(self));
        }
        let kind = PartnerKind::parse(&self.kind).unwrap_or(PartnerKind::Customer);
        if Self::name_taken(db, self.tenant_id, kind, &name, Some(self.id)).await? {
            return Ok(Err(CategoryError::NameTaken));
        }
        let mut category = self.into_active_model();
        category.name = ActiveValue::set(name);
        match category.update(db).await {
            Ok(category) => Ok(Ok(category)),
            Err(err) if matches!(err.sql_err(), Some(SqlErr::UniqueConstraintViolation(_))) => {
                Ok(Err(CategoryError::NameTaken))
            }
            Err(err) => Err(err.into()),
        }
    }
}
