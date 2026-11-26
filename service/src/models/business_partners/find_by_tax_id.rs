use loco_rs::prelude::*;
use sea_orm::sea_query::Expr;

use super::PartnerKind;
use crate::models::_entities::business_partners::{Column, Entity, Model};

impl Model {
    /// The tenant's customer or vendor, archived ones included, that already uses `tax_id`: the
    /// oldest one when there are several. Dots, dashes and spaces are ignored, so
    /// `02.345.678.9-012.000` finds `023456789012000`. `except` leaves one partner out (the one
    /// being edited). A `tax_id` with no digit finds nothing.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn find_by_tax_id<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        kind: PartnerKind,
        tax_id: &str,
        except: Option<Uuid>,
    ) -> ModelResult<Option<Self>> {
        let digits: String = tax_id.chars().filter(char::is_ascii_digit).collect();
        if digits.is_empty() {
            return Ok(None);
        }
        let mut query = Entity::find()
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::Kind.eq(kind.as_str()))
            .filter(Expr::cust_with_values(
                "regexp_replace(tax_id, '[^0-9]', '', 'g') = ?",
                [digits],
            ));
        if let Some(id) = except {
            query = query.filter(Column::Id.ne(id));
        }
        Ok(query
            .order_by_asc(Column::CreatedAt)
            .order_by_asc(Column::Id)
            .one(db)
            .await?)
    }
}
