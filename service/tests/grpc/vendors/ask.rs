use sea_orm::DatabaseConnection;
use tonic::{Request, Status};
use zerpto_partner::grpc::vendors::VendorsService;
use zerpto_proto::partner::v1::{
    vendors_server::Vendors, BatchGetVendorsRequest, BatchGetVendorsResponse, GetVendorRequest,
    Vendor, VendorStatus,
};

/// `GetVendor` as a caller sees it, without a network.
pub async fn status(
    db: &DatabaseConnection,
    tenant: &str,
    vendor: &str,
) -> (VendorStatus, Option<Vendor>) {
    let response = VendorsService::new(db.clone())
        .get_vendor(Request::new(GetVendorRequest {
            tenant_id: tenant.to_string(),
            vendor_id: vendor.to_string(),
        }))
        .await
        .expect("a normal answer")
        .into_inner();
    (response.status(), response.vendor)
}

/// `BatchGetVendors` as a caller sees it, without a network.
pub async fn batch(
    db: &DatabaseConnection,
    tenant: &str,
    ids: &[String],
) -> Result<BatchGetVendorsResponse, Status> {
    VendorsService::new(db.clone())
        .batch_get_vendors(Request::new(BatchGetVendorsRequest {
            tenant_id: tenant.to_string(),
            vendor_ids: ids.to_vec(),
        }))
        .await
        .map(tonic::Response::into_inner)
}
