use zerpto_proto::common::v1::Address;

use crate::models::address;

impl From<address::Address> for Address {
    fn from(address: address::Address) -> Self {
        Self {
            region_id: address.region_id.map(|id| id.to_string()),
            line1: address.line1,
            line2: address.line2,
            country: address.country,
            province: address.province,
            district: address.district,
            sub_district: address.sub_district,
            village: address.village,
            postal_code: address.postal_code,
        }
    }
}
