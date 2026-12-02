use tracing_bunyan_formatter::{BunyanFormattingLayer, JsonStorageLayer};
use tracing_subscriber::{layer::SubscriberExt, EnvFilter, Registry};

// pub fn init() -> anyhow::Result<()> {
//     tracing_subscriber::fmt()
//         .json()
//         .with_env_filter(
//             EnvFilter::try_from_default_env()
//                 .unwrap_or_else(|_| "info,tower_http=info,sqlx=warn".into()),
//         )
//         .with_target(true)
//         .with_file(true)
//         .with_line_number(true)
//         .try_init()
//         .map_err(|error| anyhow::anyhow!("Failed to initialize tracing:{error}"))
// }
//

pub fn init() -> anyhow::Result<()> {
    let subscriber = Registry::default()
        .with(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,tower_http=info,sqlx=warn".into()),
        )
        .with(JsonStorageLayer)
        .with(BunyanFormattingLayer::new(
            "leptos-question-bank".into(),
            std::io::stdout,
        ));
    tracing::subscriber::set_global_default(subscriber)
        .map_err(|error| anyhow::anyhow!("Failed to initialize tracing:{error}"))
}
