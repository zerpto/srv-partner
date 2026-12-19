use async_trait::async_trait;
use loco_rs::{
    app::{AppContext, Hooks, Initializer},
    bgworker::{BackgroundWorker, Queue},
    boot::{create_app, BootResult, StartMode},
    config::Config,
    controller::AppRoutes,
    db::truncate_table,
    environment::Environment,
    task::Tasks,
    Result,
};
use migration::Migrator;
use std::path::Path;

use zerpto_core::{
    bootstrap,
    events::{cleanup::OutboxCleanup, outbox},
    iam::IamAuthorizer,
    initializers::{Authorization, Events, NotFound, QueryLog, Sentry},
};

use crate::{
    events::subscriptions::subscriptions,
    http,
    initializers::grpc::GrpcServer,
    models::{business_partners, partner_bank_accounts, partner_categories, partner_contacts},
    tasks::SeedCategories,
    workers::downloader::DownloadWorker,
};

pub struct App;
#[async_trait]
impl Hooks for App {
    fn app_name() -> &'static str {
        env!("CARGO_CRATE_NAME")
    }

    fn app_version() -> String {
        format!(
            "{} ({})",
            env!("CARGO_PKG_VERSION"),
            option_env!("BUILD_SHA")
                .or(option_env!("GITHUB_SHA"))
                .unwrap_or("dev")
        )
    }

    async fn boot(
        mode: StartMode,
        environment: &Environment,
        config: Config,
    ) -> Result<BootResult> {
        create_app::<Self, Migrator>(mode, environment, config).await
    }

    async fn after_context(ctx: AppContext) -> Result<AppContext> {
        bootstrap::after_context(ctx).await
    }

    async fn initializers(_ctx: &AppContext) -> Result<Vec<Box<dyn Initializer>>> {
        Ok(vec![
            Box::new(Sentry),
            Box::new(NotFound),
            Box::new(Authorization(IamAuthorizer::build)),
            Box::new(QueryLog),
            Box::new(GrpcServer),
            Box::new(Events(subscriptions)),
        ])
    }

    fn routes(_ctx: &AppContext) -> AppRoutes {
        AppRoutes::with_default_routes() // controller routes below
            .add_route(http::manifest::routes())
            .add_routes(http::v1::routing::routes())
    }
    async fn connect_workers(ctx: &AppContext, queue: &Queue) -> Result<()> {
        queue.register(DownloadWorker::build(ctx)).await?;
        Ok(())
    }

    #[allow(unused_variables)]
    fn register_tasks(tasks: &mut Tasks) {
        // tasks-inject (do not remove)
        tasks.register(OutboxCleanup);
        tasks.register(SeedCategories);
    }
    async fn truncate(ctx: &AppContext) -> Result<()> {
        truncate_table(&ctx.db, outbox::Entity).await?;
        // Children before what they point to.
        truncate_table(&ctx.db, partner_contacts::Entity).await?;
        truncate_table(&ctx.db, partner_bank_accounts::Entity).await?;
        truncate_table(&ctx.db, business_partners::Entity).await?;
        truncate_table(&ctx.db, partner_categories::Entity).await?;
        Ok(())
    }
    async fn seed(_ctx: &AppContext, _base: &Path) -> Result<()> {
        Ok(())
    }
}
