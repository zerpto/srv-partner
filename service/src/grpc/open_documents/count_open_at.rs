use uuid::Uuid;
use zerpto_core::{helpers, http::problem::Problem};
use zerpto_proto::invoicing::v1::{
    open_documents_client::OpenDocumentsClient, CountOpenBillsRequest, CountOpenInvoicesRequest,
};

use super::unavailable::unavailable;
use crate::models::business_partners::PartnerKind;

/// [`count_open`](super::count_open) for the invoicing service at `url`. An
/// empty `url` skips the check (`Ok(None)`) and logs a warning.
///
/// # Errors
///
/// `503 invoicing_unavailable` for an invalid address or any gRPC failure.
pub async fn count_open_at(
    url: &str,
    kind: PartnerKind,
    tenant_id: Uuid,
    partner_id: Uuid,
) -> Result<Option<u32>, Problem> {
    if url.trim().is_empty() {
        tracing::warn!(
            kind = kind.as_str(),
            %partner_id,
            "INVOICING_GRPC_URL is not set: archiving without checking open invoices or bills"
        );
        return Ok(None);
    }
    let channel = helpers::channel(url).map_err(|err| {
        tracing::error!(error = %err, "invalid invoicing gRPC url");
        unavailable()
    })?;
    let mut client = OpenDocumentsClient::new(channel);
    let (tenant_id, partner_id) = (tenant_id.to_string(), partner_id.to_string());
    let count = match kind {
        PartnerKind::Customer => client
            .count_open_invoices(CountOpenInvoicesRequest {
                tenant_id,
                customer_id: partner_id,
            })
            .await
            .map(|response| response.into_inner().open_count),
        PartnerKind::Vendor => client
            .count_open_bills(CountOpenBillsRequest {
                tenant_id,
                vendor_id: partner_id,
            })
            .await
            .map(|response| response.into_inner().open_count),
    };
    count.map(Some).map_err(|status| {
        tracing::error!(%status, "invoicing open-documents call failed");
        unavailable()
    })
}
