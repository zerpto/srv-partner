use sea_orm::DatabaseConnection;
use tonic::{Request, Status};
use zerpto_partner::grpc::customers::CustomersService;
use zerpto_proto::partner::v1::{
    customers_server::Customers, BatchGetCustomersRequest, BatchGetCustomersResponse, Customer,
    CustomerStatus, GetCustomerRequest,
};

/// `GetCustomer` as a caller sees it, without a network.
pub async fn status(
    db: &DatabaseConnection,
    tenant: &str,
    customer: &str,
) -> (CustomerStatus, Option<Customer>) {
    let response = CustomersService::new(db.clone())
        .get_customer(Request::new(GetCustomerRequest {
            tenant_id: tenant.to_string(),
            customer_id: customer.to_string(),
        }))
        .await
        .expect("a normal answer")
        .into_inner();
    (response.status(), response.customer)
}

/// `BatchGetCustomers` as a caller sees it, without a network.
pub async fn batch(
    db: &DatabaseConnection,
    tenant: &str,
    ids: &[String],
) -> Result<BatchGetCustomersResponse, Status> {
    CustomersService::new(db.clone())
        .batch_get_customers(Request::new(BatchGetCustomersRequest {
            tenant_id: tenant.to_string(),
            customer_ids: ids.to_vec(),
        }))
        .await
        .map(tonic::Response::into_inner)
}
