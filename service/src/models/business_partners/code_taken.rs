use loco_rs::prelude::*;

use super::PartnerKind;
use crate::models::_entities::business_partners::{Column, Entity, Model};

impl Model {
    /// Whether a partner of the same kind in the tenant, archived ones included,
    /// uses `code`. `except` leaves one partner out (the one being changed).
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn code_taken<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        kind: PartnerKind,
        code: &str,
        except: Option<Uuid>,
    ) -> ModelResult<bool> {
        let mut query = Entity::find()
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::Kind.eq(kind.as_str()))
            .filter(Column::Code.eq(code));
        if let Some(id) = except {
            query = query.filter(Column::Id.ne(id));
        }
        Ok(query.one(db).await?.is_some())
    }
}
