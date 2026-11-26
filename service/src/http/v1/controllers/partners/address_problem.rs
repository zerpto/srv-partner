use zerpto_core::http::problem::Problem;

use crate::models::address::AddressError;

pub(super) fn address_problem(err: &AddressError) -> Problem {
    match err {
        AddressError::UnknownRegion => {
            Problem::unprocessable("unknown_region", "This region does not exist.")
                .field("address.region_id")
        }
        AddressError::RegionRequired => Problem::unprocessable(
            "region_required",
            "Pick a region for this country; its address cannot be typed by hand.",
        )
        .field("address.region_id"),
        AddressError::RegionTooShallow => Problem::unprocessable(
            "region_too_shallow",
            "Pick a region deeper in the hierarchy for this country.",
        )
        .field("address.region_id"),
        AddressError::CountryRequired => Problem::unprocessable(
            "country_required",
            "An address without a region needs a valid country code.",
        )
        .field("address.country"),
    }
}
