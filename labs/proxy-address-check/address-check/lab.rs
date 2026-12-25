//! Local only: the real proxy with a login server at 10.9.9.9, until it is killed.
use runtime::{ProxyLocalData, ProxyRuntimeConfig};
use tracing::{field, span, Event, Metadata};

struct Print;
struct Words(String);
impl field::Visit for Words {
    fn record_debug(&mut self, field: &field::Field, value: &dyn std::fmt::Debug) {
        self.0 += &format!(" {field}={value:?}");
    }
}
impl tracing::Subscriber for Print {
    fn enabled(&self, metadata: &Metadata<'_>) -> bool {
        *metadata.level() <= tracing::Level::WARN
    }
    fn new_span(&self, _: &span::Attributes<'_>) -> span::Id {
        span::Id::from_u64(1)
    }
    fn record(&self, _: &span::Id, _: &span::Record<'_>) {}
    fn record_follows_from(&self, _: &span::Id, _: &span::Id) {}
    fn event(&self, event: &Event<'_>) {
        let mut words = Words(String::new());
        event.record(&mut words);
        println!("{}{}", event.metadata().level(), words.0);
    }
    fn enter(&self, _: &span::Id) {}
    fn exit(&self, _: &span::Id) {}
}

#[tokio::test]
async fn lab() {
    tracing::subscriber::set_global_default(Print).unwrap();
    let mut config = ProxyRuntimeConfig::loopback_test(5998, 0);
    config.listen_port = 0;
    config.upstream_host = std::env::var("LAB_SERVER").unwrap_or("10.9.9.9".into());
    let (event_tx, mut events) = tokio::sync::mpsc::channel(8);
    let handle = runtime::udp::UdpProxyHandle::start(
        config,
        ProxyLocalData::default(),
        tokio_util::sync::CancellationToken::new(),
        event_tx,
        None,
    )
    .await
    .expect("start proxy");
    println!("PORT {}", handle.listen_addr.port());
    while events.recv().await.is_some() {}
}
