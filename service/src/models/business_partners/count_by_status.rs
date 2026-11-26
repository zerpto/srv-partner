use loco_rs::prelude::*;
use sea_orm::{
    sea_query::{Expr, Func},
    QuerySelect,
};

use super::{PartnerCounts, PartnerKind, PartnerStatus};
use crate::models::_entities::business_partners::{Column, Entity, Model};

impl Model {
    /// How many customers or vendors the tenant has, active and archived, in one query. The
    /// counts ignore the filters of a list: they are the tenant's totals.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn count_by_status<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        kind: PartnerKind,
    ) -> ModelResult<PartnerCounts> {
        let rows: Vec<(String, i64)> = Entity::find()
            .select_only()
            .column(Column::Status)
            .expr(Func::count(Expr::col(Column::Id)))
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::Kind.eq(kind.as_str()))
            .group_by(Column::Status)
            .into_tuple()
            .all(db)
            .await?;
        let mut counts = PartnerCounts::default();
        for (status, count) in rows {
            let count = u64::try_from(count).unwrap_or(0);
            match PartnerStatus::parse(&status) {
                Some(PartnerStatus::Active) => counts.active = count,
                Some(PartnerStatus::Archived) => counts.archived = count,
                None => {}
            }
        }
        Ok(counts)
    }
}
