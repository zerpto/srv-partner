use loco_rs::{model::query::PageResponse, prelude::*};
use sea_orm::{
    sea_query::{Expr, ExprTrait, Func},
    QuerySelect, QueryTrait,
};

use super::{Filter, PartnerKind, Sort, SortField};
use crate::models::{
    _entities::business_partners::{Column, Entity, Model},
    partner_contacts,
};

impl Model {
    /// A page of the tenant's customers or vendors, archived ones included
    /// unless `filter` leaves them out. Ported from the monolith.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn list_for_tenant(
        db: &DatabaseConnection,
        tenant_id: Uuid,
        kind: PartnerKind,
        filter: &Filter,
        sort: Sort,
        pagination: &query::PaginationQuery,
    ) -> ModelResult<PageResponse<Self>> {
        let mut condition = Condition::all()
            .add(Column::TenantId.eq(tenant_id))
            .add(Column::Kind.eq(kind.as_str()));
        if let Some(status) = filter.status {
            condition = condition.add(Column::Status.eq(status.as_str()));
        }
        if let Some(q) = filter.q.as_deref().map(str::trim).filter(|q| !q.is_empty()) {
            let pattern = format!("%{}%", q.to_lowercase());
            // The city of an address is its district.
            let mut matches = Condition::any();
            for column in [
                Column::Code,
                Column::Name,
                Column::Email,
                Column::TaxId,
                Column::District,
            ] {
                matches =
                    matches.add(Expr::expr(Func::lower(Expr::col(column))).like(pattern.clone()));
            }
            let mut contacts = partner_contacts::Entity::find()
                .select_only()
                .column(partner_contacts::Column::BusinessPartnerId)
                .filter(partner_contacts::Column::TenantId.eq(tenant_id))
                .filter(
                    Expr::expr(Func::lower(Expr::col(partner_contacts::Column::Name)))
                        .like(pattern),
                );
            matches = matches.add(Column::Id.in_subquery(QueryTrait::query(&mut contacts).take()));
            condition = condition.add(matches);
        }
        if let Some(category_id) = filter.category_id {
            condition = condition.add(Column::CategoryId.eq(category_id));
        }
        if let Some(salesperson_id) = filter.salesperson_id {
            condition = condition.add(Column::SalespersonId.eq(salesperson_id));
        }
        if let Some(after) = filter.created_after {
            condition = condition.add(Column::CreatedAt.gt(after.fixed_offset()));
        }
        if let Some(before) = filter.created_before {
            condition = condition.add(Column::CreatedAt.lt(before.fixed_offset()));
        }
        let column = match sort.field {
            SortField::Code => Column::Code,
            SortField::Name => Column::Name,
            SortField::CreatedAt => Column::CreatedAt,
        };
        let order = if sort.descending {
            Order::Desc
        } else {
            Order::Asc
        };
        // `id` breaks ties so pages never overlap.
        let select = Entity::find()
            .order_by(column, order.clone())
            .order_by(Column::Id, order);
        query::paginate(db, select, Some(condition), pagination)
            .await
            .map_err(ModelError::wrap)
    }
}
