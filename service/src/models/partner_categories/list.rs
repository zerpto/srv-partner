use loco_rs::{model::query::PageResponse, prelude::*};
use sea_orm::sea_query::{Expr, ExprTrait, Func};

use crate::models::{
    _entities::partner_categories::{Column, Entity, Model},
    business_partners::PartnerKind,
};

impl Model {
    /// A page of the tenant's categories by name, of one kind when `kind` is
    /// given and with `q` in the name (ignoring case).
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn list_for_tenant(
        db: &DatabaseConnection,
        tenant_id: Uuid,
        kind: Option<PartnerKind>,
        q: Option<&str>,
        pagination: &query::PaginationQuery,
    ) -> ModelResult<PageResponse<Self>> {
        let mut condition = Condition::all().add(Column::TenantId.eq(tenant_id));
        if let Some(kind) = kind {
            condition = condition.add(Column::Kind.eq(kind.as_str()));
        }
        if let Some(q) = q.map(str::trim).filter(|q| !q.is_empty()) {
            let pattern = format!("%{}%", q.to_lowercase());
            condition =
                condition.add(Expr::expr(Func::lower(Expr::col(Column::Name))).like(pattern));
        }
        // `id` breaks ties so pages never overlap.
        let select = Entity::find()
            .order_by(Column::Name, Order::Asc)
            .order_by(Column::Id, Order::Asc);
        query::paginate(db, select, Some(condition), pagination)
            .await
            .map_err(ModelError::wrap)
    }
}
