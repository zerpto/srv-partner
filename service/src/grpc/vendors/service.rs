use std::collections::HashSet;

use sea_orm::DatabaseConnection;
use tonic::{Request, Response, Status};
use zerpto_proto::partner::v1::{
    vendors_server::Vendors, BatchGetVendorsRequest, BatchGetVendorsResponse, GetVendorRequest,
    GetVendorResponse, VendorStatus,
};

use super::{describe::describe, status::proto_status};
use crate::{
    grpc::{batch_ids::BatchIds, parse_id::parse_id},
    models::business_partners::{Model, PartnerKind},
};

/// The `Vendors` gRPC service.
///
/// An unknown or malformed id is a normal answer (`VENDOR_STATUS_NOT_FOUND`, or listed in
/// `not_found_ids`); only a failed query is a gRPC error status.
///
/// A customer's id is not found here. Everything is scoped by `tenant_id`.
pub struct VendorsService {
    db: DatabaseConnection,
}

impl VendorsService {
    #[must_use]
    pub const fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[tonic::async_trait]
impl Vendors for VendorsService {
    async fn get_vendor(
        &self,
        request: Request<GetVendorRequest>,
    ) -> Result<Response<GetVendorResponse>, Status> {
        let request = request.into_inner();
        let not_found = || {
            Response::new(GetVendorResponse {
                status: VendorStatus::NotFound.into(),
                vendor: None,
            })
        };
        let (Some(tenant_id), Some(id)) =
            (parse_id(&request.tenant_id), parse_id(&request.vendor_id))
        else {
            return Ok(not_found());
        };
        let vendor = Model::find_in_tenant(&self.db, tenant_id, PartnerKind::Vendor, id)
            .await
            .map_err(|err| {
                tracing::error!(error = %err, "get_vendor query failed");
                Status::internal("The vendor could not be read.")
            })?;
        Ok(vendor.map_or_else(not_found, |vendor| {
            Response::new(GetVendorResponse {
                status: proto_status(&vendor.status).into(),
                vendor: Some(describe(vendor)),
            })
        }))
    }

    async fn batch_get_vendors(
        &self,
        request: Request<BatchGetVendorsRequest>,
    ) -> Result<Response<BatchGetVendorsResponse>, Status> {
        let request = request.into_inner();
        let ids = BatchIds::parse(&request.vendor_ids)?;
        let Some(tenant_id) = parse_id(&request.tenant_id) else {
            // No such tenant: nothing is found.
            return Ok(Response::new(BatchGetVendorsResponse {
                vendors: Vec::new(),
                not_found_ids: ids.not_found(&HashSet::new()),
            }));
        };
        let found =
            Model::find_many_in_tenant(&self.db, tenant_id, PartnerKind::Vendor, ids.uuids())
                .await
                .map_err(|err| {
                    tracing::error!(error = %err, "batch_get_vendors query failed");
                    Status::internal("The vendors could not be read.")
                })?;
        let not_found_ids = ids.not_found(&found.iter().map(|vendor| vendor.id).collect());
        Ok(Response::new(BatchGetVendorsResponse {
            vendors: found.into_iter().map(describe).collect(),
            not_found_ids,
        }))
    }
}
