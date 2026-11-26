use std::collections::HashSet;

use sea_orm::DatabaseConnection;
use tonic::{Request, Response, Status};
use zerpto_proto::partner::v1::{
    customers_server::Customers, BatchGetCustomersRequest, BatchGetCustomersResponse,
    CustomerStatus, GetCustomerRequest, GetCustomerResponse,
};

use super::{describe::describe, status::proto_status};
use crate::{
    grpc::{batch_ids::BatchIds, parse_id::parse_id},
    models::business_partners::{Model, PartnerKind},
};

/// The `Customers` gRPC service.
///
/// An unknown or malformed id is a normal answer (`CUSTOMER_STATUS_NOT_FOUND`, or listed in
/// `not_found_ids`); only a failed query is a gRPC error status.
///
/// A vendor's id is not found here. Everything is scoped by `tenant_id`.
pub struct CustomersService {
    db: DatabaseConnection,
}

impl CustomersService {
    #[must_use]
    pub const fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

#[tonic::async_trait]
impl Customers for CustomersService {
    async fn get_customer(
        &self,
        request: Request<GetCustomerRequest>,
    ) -> Result<Response<GetCustomerResponse>, Status> {
        let request = request.into_inner();
        let not_found = || {
            Response::new(GetCustomerResponse {
                status: CustomerStatus::NotFound.into(),
                customer: None,
            })
        };
        let (Some(tenant_id), Some(id)) =
            (parse_id(&request.tenant_id), parse_id(&request.customer_id))
        else {
            return Ok(not_found());
        };
        let customer = Model::find_in_tenant(&self.db, tenant_id, PartnerKind::Customer, id)
            .await
            .map_err(|err| {
                tracing::error!(error = %err, "get_customer query failed");
                Status::internal("The customer could not be read.")
            })?;
        Ok(customer.map_or_else(not_found, |customer| {
            Response::new(GetCustomerResponse {
                status: proto_status(&customer.status).into(),
                customer: Some(describe(customer)),
            })
        }))
    }

    async fn batch_get_customers(
        &self,
        request: Request<BatchGetCustomersRequest>,
    ) -> Result<Response<BatchGetCustomersResponse>, Status> {
        let request = request.into_inner();
        let ids = BatchIds::parse(&request.customer_ids)?;
        let Some(tenant_id) = parse_id(&request.tenant_id) else {
            // No such tenant: nothing is found.
            return Ok(Response::new(BatchGetCustomersResponse {
                customers: Vec::new(),
                not_found_ids: ids.not_found(&HashSet::new()),
            }));
        };
        let found =
            Model::find_many_in_tenant(&self.db, tenant_id, PartnerKind::Customer, ids.uuids())
                .await
                .map_err(|err| {
                    tracing::error!(error = %err, "batch_get_customers query failed");
                    Status::internal("The customers could not be read.")
                })?;
        let not_found_ids = ids.not_found(&found.iter().map(|customer| customer.id).collect());
        Ok(Response::new(BatchGetCustomersResponse {
            customers: found.into_iter().map(describe).collect(),
            not_found_ids,
        }))
    }
}
