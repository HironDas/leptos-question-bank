#[cfg(feature = "test-fullstack")]
use infra::{common::ServiceContext, DatabaseSettingsExt};
use shared::configuration::DatabaseSettings;
use sqlx::{Connection, Executor, PgConnection, PgPool};

#[cfg(feature = "test-fullstack")]
pub struct TestApp {
    pub address: String,
    pub ctx: ServiceContext,
    // pub _port: u16,
    pub pool: PgPool,
}

#[cfg(feature = "test-fullstack")]
pub async fn spawn_app() -> TestApp {
    // let _runtime = leptos_reactive::create_runtime();

    use leptos_question_bank::Application;
    use shared::configuration::get_configuration;

    let configuration = {
        let mut c = get_configuration().expect("Failed to read configuration");
        c.database.database_name = uuid::Uuid::new_v4().to_string();
        c.application.port = 0;
        c
    };
    let db_pool = configure_database(&configuration.database).await;

    let application = Application::build(configuration.clone())
        .await
        .expect("Failed to build server");

    println!("Before Application::build");

    let application_port = application.port();
    let address = format!("http://127.0.0.1:{}", application_port);

    let _ = tokio::spawn(application.run_until_stopped());

    println!("After server spawn");

    let secret: [u8; 32] = [42u8; 32];

    let ctx = ServiceContext::new(db_pool.clone(), secret).unwrap();

    TestApp {
        address,
        ctx, //get_connection_pool(&configuration.database),
        pool: db_pool,
    }
}

pub async fn configure_database(config: &DatabaseSettings) -> PgPool {
    let mut connection = PgConnection::connect_with(&config.without_db())
        .await
        .expect("Failed to connect to Postgres");

    connection
        .execute(format!(r#"CREATE DATABASE "{}";"#, config.database_name).as_str())
        .await
        .expect("Failed to create database");

    let connection_pool = sqlx::PgPool::connect_with(config.with_db())
        .await
        .expect("Failed to connect to Postgres");

    sqlx::migrate!("./migrations")
        .run(&connection_pool)
        .await
        .expect("Failed to run migrations");

    connection_pool
}
