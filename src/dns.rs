use std::{collections::HashMap, net::IpAddr, sync::Mutex, time::{Duration, Instant}};
use once_cell::sync::Lazy;
use trust_dns_resolver::{config::{ResolverConfig, ResolverOpts}, TokioAsyncResolver};

static CACHE: Lazy<Mutex<HashMap<IpAddr, (String, Instant)>>> = Lazy::new(|| Mutex::new(HashMap::new()));

/// Perform reverse DNS lookup with 10-minute TTL cache
pub async fn reverse(ip: IpAddr) -> Option<String> {
    // 10 min TTL cache
    if let Some((name, at)) = CACHE.lock().unwrap().get(&ip).cloned() {
        if at.elapsed() < Duration::from_secs(600) { return Some(name); }
    }

    let resolver = TokioAsyncResolver::tokio(ResolverConfig::default(), ResolverOpts::default());
    let ptr = resolver.reverse_lookup(ip).await.ok()?;
    let name = ptr.iter().next()?.to_utf8();
    CACHE.lock().unwrap().insert(ip, (name.clone(), Instant::now()));
    Some(name)
}
