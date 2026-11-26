use zerpto_core::http::problem::Problem;

pub(super) fn unavailable() -> Problem {
    Problem::service_unavailable(
        "reference_data_unavailable",
        "The address could not be checked. Try again shortly.",
    )
}
