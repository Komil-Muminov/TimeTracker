use std::error::Error;
use std::net::SocketAddr;
use std::process::ExitCode;
use std::sync::Arc;

use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

use timetracker_server::config::{self, AppConfig};
use timetracker_server::modules::{auth, time_entries};
use timetracker_server::shared::auth::AuthSettings;
use timetracker_server::shared::{db, seed};
use timetracker_server::state::AppState;
use timetracker_server::app;

const DEFAULT_LOG_FILTER: &str = "info,tower_http=info,sqlx=warn";

#[tokio::main]
async fn main() -> ExitCode {
    config::load_env_file();
    init_tracing();

    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            tracing::error!(error = %err, "сервер остановлен с ошибкой");
            ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<(), Box<dyn Error>> {
    let config = AppConfig::from_env()?;
    let pool = db::connect(&config).await?;
    db::migrate(&pool).await?;

    auth::ensure_admin(&pool, config.admin_bootstrap.as_ref()).await?;
    if config.seed_demo_data {
        seed::seed_if_empty(&pool, config.demo_user_password.as_deref()).await?;
    }

    time_entries::spawn_auto_stop(pool.clone(), i32::try_from(config.max_timer_hours)?);

    let state = AppState {
        db: pool,
        auth: Arc::new(AuthSettings::from_config(&config)?),
    };
    let router = app::build_router(state, &config)?;
    let listener = TcpListener::bind(config.socket_addr()).await?;
    tracing::info!("сервер запущен на http://{}", config.socket_addr());

    axum::serve(listener, router.into_make_service_with_connect_info::<SocketAddr>())
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    Ok(())
}

fn init_tracing() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(DEFAULT_LOG_FILTER));
    tracing_subscriber::fmt().with_env_filter(filter).init();
}

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c().await.ok();
    };

    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut signal) = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            signal.recv().await;
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        () = ctrl_c => {},
        () = terminate => {},
    }
    tracing::info!("получен сигнал остановки, завершаю работу");
}
