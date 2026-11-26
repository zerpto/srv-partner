use loco_rs::prelude::*;
use sea_orm::sea_query::{Expr, ExprTrait, Func};

use crate::models::{
    _entities::partner_categories::{Column, Entity, Model},
    business_partners::PartnerKind,
};

impl Model {
    /// Whether a category of the same kind in the tenant has `name`, ignoring
    /// case. `except` leaves one category out (the one being renamed).
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn name_taken<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        kind: PartnerKind,
        name: &str,
        except: Option<Uuid>,
    ) -> ModelResult<bool> {
        let mut query = Entity::find()
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::Kind.eq(kind.as_str()))
            .filter(Expr::expr(Func::lower(Expr::col(Column::Name))).eq(name.to_lowercase()));
        if let Some(id) = except {
            query = query.filter(Column::Id.ne(id));
        }
        Ok(query.one(db).await?.is_some())
    }
}
