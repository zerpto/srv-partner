use loco_rs::prelude::*;

use super::PartnerKind;
use crate::models::_entities::business_partners::{Column, Entity, Model};

impl Model {
    /// The tenant's customer or vendor, archived ones included, whose code is exactly `code`.
    /// `except` leaves one partner out (the one being edited).
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn find_by_code<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        kind: PartnerKind,
        code: &str,
        except: Option<Uuid>,
    ) -> ModelResult<Option<Self>> {
        let mut query = Entity::find()
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::Kind.eq(kind.as_str()))
            .filter(Column::Code.eq(code));
        if let Some(id) = except {
            query = query.filter(Column::Id.ne(id));
        }
        Ok(query.one(db).await?)
    }
}
