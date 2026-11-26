//! The bodies and query of the partner category endpoints.

mod check_category_name;
mod check_category_type;
mod create_category_request;
mod list_categories_query;
mod rename_category_request;

pub use create_category_request::CreateCategoryRequest;
pub use list_categories_query::ListCategoriesQuery;
pub use rename_category_request::RenameCategoryRequest;
