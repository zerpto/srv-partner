use loco_rs::prelude::*;
use sea_orm::SqlErr;

use super::CategoryError;
use crate::models::_entities::partner_categories::{Column, Entity, Model};

impl Model {
    /// Deletes a category no customer or vendor is in.
    ///
    /// The foreign key of `business_partners.category_id` decides, so an archived record keeps its
    /// category too and a partner saved at the same moment cannot lose it.
    ///
    /// # Errors
    ///
    /// `Ok(Err(..))` says why it was refused; the outer error is a failed
    /// query.
    pub async fn delete_unused(
        self,
        db: &DatabaseConnection,
    ) -> ModelResult<std::result::Result<(), CategoryError>> {
        let deleted = Entity::delete_many()
            .filter(Column::TenantId.eq(self.tenant_id))
            .filter(Column::Id.eq(self.id))
            .exec(db)
            .await;
        match deleted {
            Ok(_) => Ok(Ok(())),
            Err(err)
                if matches!(
                    err.sql_err(),
                    Some(SqlErr::ForeignKeyConstraintViolation(_))
                ) =>
            {
                Ok(Err(CategoryError::InUse))
            }
            Err(err) => Err(err.into()),
        }
    }
}
