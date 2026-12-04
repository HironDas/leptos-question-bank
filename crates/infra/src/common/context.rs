use std::sync::Arc;

use domain::Result;
use secrecy::SecretBox;
use sqlx::PgPool;
pub type RateLimitSecret = SecretBox<[u8; 32]>;

#[derive(Clone)]
pub struct ServiceContext {
    pub(crate) pool: PgPool,
    pub(crate) rate_limit_secret: Arc<RateLimitSecret>,
}

impl ServiceContext {
    pub fn new(pool: PgPool, secret: [u8; 32]) -> Result<Self> {
        let secret_key = RateLimitSecret::init_with(|| secret);
        Ok(Self {
            pool,
            rate_limit_secret: Arc::new(secret_key),
        })
    }

    pub fn pool(&self) -> &PgPool {
        &self.pool
    }
}
