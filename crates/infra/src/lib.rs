pub mod auth;
pub mod common;
pub mod question;
pub mod rate_limit;
pub mod settings;
pub mod user;

use shared::configuration::DatabaseSettings;
use sqlx::postgres::PgConnectOptions;

pub trait DatabaseSettingsExt {
    fn without_db(&self) -> PgConnectOptions;

    fn with_db(&self) -> PgConnectOptions;
}

impl DatabaseSettingsExt for DatabaseSettings {
    fn without_db(&self) -> PgConnectOptions {
        //use leptos::logging::log;
        use secrecy::ExposeSecret;
        use sqlx::postgres::PgSslMode;

        let ssl_mode = match self.require_ssl {
            true => PgSslMode::Require,
            false => PgSslMode::Prefer,
        };
        // log!("Database Name: {}", self.database_name);
        PgConnectOptions::new()
            .host(&self.host)
            .port(self.port)
            .username(&self.username)
            .password(&self.password.expose_secret())
            .ssl_mode(ssl_mode)
    }

    fn with_db(&self) -> PgConnectOptions {
        self.without_db().database(&self.database_name)
        //.log_statements(tracing::log::LevelFilter::Trace)
    }
}
