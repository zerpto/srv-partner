use zerpto_core::http::problem::Problem;

pub(super) fn unavailable() -> Problem {
    Problem::service_unavailable(
        "invoicing_unavailable",
        "Open invoices and bills could not be checked. Try again shortly.",
    )
}
