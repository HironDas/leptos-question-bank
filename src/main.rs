#[cfg(feature = "ssr")]
#[tokio::main]
async fn main() {
    use leptos_question_bank::{configuration::get_configuration, Application};

    use tracing_subscriber::EnvFilter;

    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .with_target(true)
        .with_file(true)
        .with_line_number(true)
        .init();

    tracing::info!("Starting question bank application");

    let configuration = get_configuration().expect("Failed to get configuration");
    let application = Application::build(configuration)
        .await
        .expect("Failed to build application");
    application
        .run_until_stopped()
        .await
        .expect("Application not running");
}

#[cfg(not(feature = "ssr"))]
pub fn main() {
    // no client-side main function
    // unless we want this to work with e.g., Trunk for pure client-side testing
    // see lib.rs for hydration function instead
}
