#![recursion_limit = "512"]
pub mod app;
pub mod components;
// pub mod configuration;
// pub mod domain;
pub mod pages;
pub mod server_function;
pub mod util;

#[cfg(feature = "ssr")]
use std::io::ErrorKind;
#[cfg(feature = "ssr")]
use std::net::SocketAddr;

#[cfg(feature = "ssr")]
use axum::extract::connect_info::IntoMakeServiceWithConnectInfo;
#[cfg(feature = "ssr")]
use infra::common::ServiceContext;
#[cfg(feature = "ssr")]
use infra::DatabaseSettingsExt;

#[cfg(feature = "ssr")]
use secrecy::ExposeSecret;
pub use util::error;

#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    use crate::app::*;
    console_error_panic_hook::set_once();
    tracing_wasm::set_as_global_default();

    tracing::info!("Hydrating Leptos application");
    leptos::mount::hydrate_lazy(App);
}

#[cfg(feature = "ssr")]
use axum::body::Body;

#[cfg(feature = "ssr")]
use axum::http::Uri;
#[cfg(feature = "ssr")]
use axum::response::IntoResponse;
#[cfg(feature = "ssr")]
use axum::{extract::State, http::Request};
#[cfg(feature = "ssr")]
use axum_extra::extract::CookieJar;
#[cfg(feature = "ssr")]
use axum_server::Server;

#[cfg(feature = "ssr")]
use leptos::prelude::*;

#[cfg(feature = "ssr")]
use sqlx::PgPool;

#[cfg(feature = "ssr")]
use shared::configuration::{ApplicationSettings, DatabaseSettings, Settings};

#[cfg(feature = "ssr")]
use crate::app::shell;

#[cfg(feature = "ssr")]
pub struct Application {
    port: u16,
    server: Server,
    // service: IntoMakeService<axum::Router>,
    service: IntoMakeServiceWithConnectInfo<axum::Router, SocketAddr>,
}

#[cfg(feature = "ssr")]
impl Application {
    #[cfg(feature = "ssr")]
    pub async fn build(configuration: Settings) -> Result<Self, std::io::Error> {
        let rate_limit_secret = load_rate_limit_secret(&configuration.application)?;
        let connection_pool = get_connection_pool(&configuration.database);
        let listener = std::net::TcpListener::bind(format!(
            "{}:{}",
            configuration.application.host, configuration.application.port
        ))?;

        let port = listener.local_addr().unwrap().port();
        let application_server = run(listener, connection_pool, rate_limit_secret).await?;

        Ok(Self {
            port,
            server: application_server.0,
            service: application_server.1,
        })
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    #[cfg(feature = "ssr")]
    pub async fn run_until_stopped(self) -> Result<(), std::io::Error> {
        self.server.serve(self.service).await
    }
}

#[cfg(feature = "ssr")]
#[derive(Clone)]
pub struct AppState {
    pub leptos_options: LeptosOptions,
    pub ctx: ServiceContext,
}

#[cfg(feature = "ssr")]
impl axum::extract::FromRef<AppState> for LeptosOptions {
    fn from_ref(state: &AppState) -> Self {
        state.leptos_options.clone()
    }
}

#[cfg(feature = "ssr")]
pub async fn run(
    listener: std::net::TcpListener,
    db_pool: PgPool,
    rate_limit_secret: [u8; 32],
) -> Result<
    (
        Server,
        IntoMakeServiceWithConnectInfo<axum::Router, SocketAddr>,
    ),
    std::io::Error,
> {
    // use std::sync::Arc;

    use crate::app::App;
    // use crate::util::auth_middleware::auth_middleware;
    use axum::routing::get;
    use axum::Router;
    // use leptos::logging::log;
    use leptos::prelude::*;
    use leptos_axum::{generate_route_list, LeptosRoutes};
    use tower_http::compression::CompressionLayer;

    use tower_http::trace::{
        DefaultMakeSpan, DefaultOnFailure, DefaultOnRequest, DefaultOnResponse, TraceLayer,
    };
    use tower_http::LatencyUnit;
    use tracing::Level;

    let trace_layer = TraceLayer::new_for_http()
        .make_span_with(
            DefaultMakeSpan::new()
                .level(Level::INFO)
                .include_headers(false),
        )
        .on_request(DefaultOnRequest::new().level(Level::DEBUG))
        .on_response(
            DefaultOnResponse::new()
                .level(Level::INFO)
                .latency_unit(LatencyUnit::Millis),
        )
        .on_failure(
            DefaultOnFailure::new()
                .level(Level::ERROR)
                .latency_unit(LatencyUnit::Millis),
        );

    let mut conf = get_configuration(Some("Cargo.toml")).unwrap();
    let site_addr = listener.local_addr().expect("Failed to get local address");
    conf.leptos_options.site_addr = site_addr;
    // log!("Configuration: {:?}", conf);
    let leptos_options = conf.leptos_options;
    //let req = leptos_options
    let addr = leptos_options.site_addr;
    // Generate the list of routes in your Leptos App
    let routes = generate_route_list(App);
    // log!("Registered {} SSR routes: {:#?}", routes.len(), routes);
    let ctx = ServiceContext::new(db_pool, rate_limit_secret).unwrap();

    let app_state = AppState {
        leptos_options,
        ctx,
    };

    // let api_protedted_router = Router::new()
    //     .route(
    //         "/api/{*fn_name}",
    //         get(leptos_server_handler).post(leptos_server_handler),
    //     )
    //     .route_layer(axum::middleware::from_fn_with_state(
    //         app_state.db_pool.clone(),
    //         auth_middleware,
    //     ));

    let app = Router::new()
        .route(
            "/api/{*fn_name}",
            get(leptos_server_handler).post(leptos_server_handler),
        )
        // Compression is scoped to the /pkg static assets only. Applying it
        // to the whole router breaks the chunked streaming SSR response
        // (leptos_handler / Resource::new_blocking) because compression
        // middleware buffers the body to compress it.
        .merge(
            Router::new()
                .route_service(
                    &leptos_axum::site_pkg_dir_service_route_path(&app_state.leptos_options),
                    leptos_axum::site_pkg_dir_service(&app_state.leptos_options),
                )
                .layer(CompressionLayer::new().gzip(true).br(true)),
        )
        .leptos_routes_with_handler(routes, leptos_handler)
        .fallback(leptos_error_handler)
        .layer(trace_layer)
        .with_state(app_state);

    // run our app with hyper
    // `axum::Server` is a re-export of `hyper::Server`
    tracing::info!("listening on http://{}", &addr);
    // let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    // let listener = std::net::TcpListener::bind(&addr)?;
    // axum::serve(listener, app.into_make_service())
    //     .await
    //     .unwrap()

    let server = Server::from_tcp(listener);
    //server.serve(app.into_make_service()).await?;
    // Ok(server)
    Ok((
        server,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    ))
}

#[cfg(feature = "ssr")]
pub fn get_connection_pool(configuration: &DatabaseSettings) -> PgPool {
    // use leptos::logging::log;
    use sqlx::postgres::PgPoolOptions;
    // log!("Database configuration: {:?}", configuration);
    PgPoolOptions::new()
        .acquire_timeout(std::time::Duration::from_secs(10))
        .connect_lazy_with(configuration.with_db())
}

#[cfg(feature = "ssr")]
pub fn load_rate_limit_secret(
    application: &ApplicationSettings,
) -> Result<[u8; 32], std::io::Error> {
    use std::io::Error;
    let secret = application.rate_limit_secret.expose_secret();
    let bytes = hex::decode(secret).map_err(|e| Error::new(ErrorKind::InvalidData, e))?;

    let secret: [u8; 32] = bytes.try_into().map_err(|_| {
        Error::new(
            ErrorKind::InvalidData,
            "LOGIN_RATE_LIMIT_SECRET must be exactly 32 bytes",
        )
    })?;
    Ok(secret)
}

#[cfg(feature = "ssr")]
async fn leptos_handler(
    State(state): State<AppState>,
    jar: CookieJar,
    req: Request<Body>,
) -> impl IntoResponse {
    // use leptos::logging::log;
    use leptos_axum::render_app_to_stream_with_context;
    // log!(
    //     "leptos_handler received request: {} {}",
    //     req.method(),
    //     req.uri()
    // );
    let handler = render_app_to_stream_with_context(
        move || {
            provide_context(state.ctx.clone());
            provide_context(jar.clone());
        },
        {
            let options = state.leptos_options.clone();
            move || shell(options.clone())
        },
    );
    handler(req).await.into_response()
}

#[cfg(feature = "ssr")]
async fn leptos_server_handler(
    State(state): State<AppState>,
    jar: CookieJar,
    req: Request<Body>,
) -> impl IntoResponse {
    use leptos::prelude::*;
    use leptos_axum::handle_server_fns_with_context;
    let handler = handle_server_fns_with_context(
        move || {
            provide_context(state.ctx.clone());
            provide_context(jar.clone());
        },
        req,
    );
    handler.await
}

#[cfg(feature = "ssr")]
async fn leptos_error_handler(
    uri: Uri,
    State(state): State<AppState>,
    req: Request<Body>,
) -> impl IntoResponse {
    let handler = leptos_axum::file_and_error_handler(move |options| shell(options.clone()));

    handler(uri, State(state.leptos_options), req)
        .await
        .into_response()
}
