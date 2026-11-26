# proto/

No `.proto` files live here. The gRPC contract this service serves,
`zerpto.partner.v1` (`Customers`: `GetCustomer`, `BatchGetCustomers`; `Vendors`:
`GetVendor`, `BatchGetVendors`), is in `contract.proto`
(`../../contract.proto/proto/zerpto/partner/v1/`) and is published in the
`zerpto-proto` crate under the feature `partner`. It is served from
`src/grpc/customers/` and `src/grpc/vendors/` and registered in `src/grpc/server.rs`.

This service is also a client of two other contracts in the same crate:
`zerpto.referencedata.v1` `Regions/ResolveAddress` (feature `reference-data`,
`src/grpc/regions/`) and `zerpto.invoicing.v1` `OpenDocuments` (feature `invoicing`,
`src/grpc/open_documents/`; invoicing does not serve it yet, see the README).

The other shared contracts are not here either. The health service is owned by
`zerpto-core` (`zerpto_core::grpc`). IAM's authorization call is in
`contract.proto` and used through `zerpto_core::iam`.

While the contracts are unstable, `Cargo.toml` depends on the local crate (`../../contract.proto/crate`), so
`contract.proto` must be checked out beside this repository. The git line is kept there as a comment.

To change the contract, change it in `contract.proto` first. Never reuse or
renumber fields; add new ones. A breaking change is a new `v2` package.
