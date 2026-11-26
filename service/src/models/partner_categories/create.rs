use loco_rs::prelude::*;
use sea_orm::SqlErr;

use super::CategoryError;
use crate::models::{
    _entities::partner_categories::{ActiveModel, Model},
    business_partners::PartnerKind,
};

impl Model {
    /// Adds a category for customers or for vendors.
    ///
    /// # Errors
    ///
    /// `Ok(Err(..))` says why it was refused; the outer error is a failed
    /// query.
    pub async fn create_in_tenant(
        db: &DatabaseConnection,
        tenant_id: Uuid,
        kind: PartnerKind,
        name: String,
    ) -> ModelResult<std::result::Result<Self, CategoryError>> {
        if Self::name_taken(db, tenant_id, kind, &name, None).await? {
            return Ok(Err(CategoryError::NameTaken));
        }
        let category = ActiveModel {
            tenant_id: ActiveValue::set(tenant_id),
            kind: ActiveValue::set(kind.as_str().to_string()),
            name: ActiveValue::set(name),
            ..Default::default()
        };
        // The unique index decides between requests that race for a name.
        match category.insert(db).await {
            Ok(category) => Ok(Ok(category)),
            Err(err) if matches!(err.sql_err(), Some(SqlErr::UniqueConstraintViolation(_))) => {
                Ok(Err(CategoryError::NameTaken))
            }
            Err(err) => Err(err.into()),
        }
    }
}
