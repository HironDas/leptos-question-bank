use anyhow::Ok;
use infra::settings;
use shared::{configuration::get_configuration, telemetry};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    telemetry::init()?;
    let settings = get_configuration();
    tracing::info!("{:#?}", settings);
    Ok(())
}
