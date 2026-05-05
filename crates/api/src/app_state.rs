use std::sync::Arc;
use tokio::sync::Mutex;
use application::service::user_service::UserService;
use app_cache::CacheClient;
use messaging::NatsClient;

#[derive(Clone)]
pub struct AppState {
    pub user_service: Arc<UserService>,
    pub cache: Arc<Mutex<CacheClient>>,
    pub nats: Arc<NatsClient>,
}
