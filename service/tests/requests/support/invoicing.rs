use tonic::{
    transport::{server::TcpIncoming, Server},
    Request, Response, Status,
};
use zerpto_proto::invoicing::v1::{
    open_documents_server::{OpenDocuments, OpenDocumentsServer},
    CountOpenBillsRequest, CountOpenBillsResponse, CountOpenInvoicesRequest,
    CountOpenInvoicesResponse,
};

/// Invoicing's `OpenDocuments`: every customer has `open` open invoices and
/// every vendor `open` open bills. Stops when dropped. Invoicing does not serve
/// this yet, so this stands in for what it will answer.
pub struct InvoicingStub(tokio::task::JoinHandle<()>);

struct Open(u32);

#[tonic::async_trait]
impl OpenDocuments for Open {
    async fn count_open_invoices(
        &self,
        _request: Request<CountOpenInvoicesRequest>,
    ) -> Result<Response<CountOpenInvoicesResponse>, Status> {
        Ok(Response::new(CountOpenInvoicesResponse {
            open_count: self.0,
        }))
    }

    async fn count_open_bills(
        &self,
        _request: Request<CountOpenBillsRequest>,
    ) -> Result<Response<CountOpenBillsResponse>, Status> {
        Ok(Response::new(CountOpenBillsResponse { open_count: self.0 }))
    }
}

impl InvoicingStub {
    /// Listens before returning, so the first request finds it.
    pub fn start(open: u32) -> Self {
        let incoming = TcpIncoming::bind("127.0.0.1:18806".parse().unwrap()).unwrap();
        Self(tokio::spawn(async move {
            Server::builder()
                .add_service(OpenDocumentsServer::new(Open(open)))
                .serve_with_incoming(incoming)
                .await
                .unwrap();
        }))
    }
}

impl Drop for InvoicingStub {
    fn drop(&mut self) {
        self.0.abort();
    }
}
