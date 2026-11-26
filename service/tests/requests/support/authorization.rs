use std::collections::HashMap;

use tonic::{
    transport::{server::TcpIncoming, Server},
    Request, Response, Status,
};
use uuid::Uuid;
use zerpto_core::iam::pb::{
    authorization_server::{Authorization, AuthorizationServer},
    AuthorizeRequest, AuthorizeResponse, Decision,
};

/// IAM: its `Authorization` allows a user the permissions granted to them here
/// and denies everyone else. Stops when dropped.
pub struct AuthorizationStub(tokio::task::JoinHandle<()>);

struct Grants(HashMap<Uuid, Vec<&'static str>>);

#[tonic::async_trait]
impl Authorization for Grants {
    async fn authorize(
        &self,
        request: Request<AuthorizeRequest>,
    ) -> Result<Response<AuthorizeResponse>, Status> {
        let request = request.into_inner();
        let allowed = self
            .0
            .iter()
            .filter(|(user, _)| request.user_id.ends_with(&user.to_string()))
            .any(|(_, held)| {
                request
                    .permission_keys
                    .iter()
                    .any(|key| held.contains(&key.as_str()))
            });
        let decision = if allowed {
            Decision::Allowed
        } else {
            Decision::Denied
        };
        Ok(Response::new(AuthorizeResponse {
            decision: decision.into(),
            feature_key: String::new(),
            feature_name: String::new(),
        }))
    }
}

impl AuthorizationStub {
    /// Listens before returning, so the first request finds it.
    pub fn start(grants: &[(Uuid, &[&'static str])]) -> Self {
        let grants = Grants(
            grants
                .iter()
                .map(|(user, keys)| (*user, keys.to_vec()))
                .collect(),
        );
        let incoming = TcpIncoming::bind("127.0.0.1:18804".parse().unwrap()).unwrap();
        Self(tokio::spawn(async move {
            Server::builder()
                .add_service(AuthorizationServer::new(grants))
                .serve_with_incoming(incoming)
                .await
                .unwrap();
        }))
    }
}

impl Drop for AuthorizationStub {
    fn drop(&mut self) {
        self.0.abort();
    }
}
