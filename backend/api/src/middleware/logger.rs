use tower_http::trace::TraceLayer;
use tower_http::classify::SharedClassifier;
use tower_http::classify::ServerErrorsAsFailures;

pub fn create_logger() -> TraceLayer<SharedClassifier<ServerErrorsAsFailures>> {
    TraceLayer::new_for_http()
}
