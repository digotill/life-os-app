//! The way to a server that has more than one address. One of them can be dead, and Windows then waits for it until the whole time is
//! gone. Here each address gets about two seconds to answer, and then the next one has its turn.

use std::time::{Duration, Instant};
use ureq::config::Config;
use ureq::unversioned::resolver::{ArrayVec, DefaultResolver, Resolver};
use ureq::unversioned::transport::{time, ConnectProxyConnector, ConnectionDetails, Connector, NextTimeout, RustlsConnector, TcpConnector, Transport};

const EACH: Duration = Duration::from_secs(2);

#[derive(Debug, Default)]
struct EachAddress(TcpConnector);

impl<In: Transport> Connector<In> for EachAddress {
    type Out = <TcpConnector as Connector<In>>::Out;
    fn connect(&self, d: &ConnectionDetails, mut chained: Option<In>) -> Result<Option<Self::Out>, ureq::Error> {
        if chained.is_some() { return self.0.connect(d, chained); }
        let (start, mut last) = (Instant::now(), None);
        for a in d.addrs.iter() {
            let left = match d.timeout.after { time::Duration::Exact(t) => t.saturating_sub(start.elapsed()), time::Duration::NotHappening => EACH };
            if left.is_zero() { break; }
            let mut addrs = ArrayVec::from_fn(|_| *a);
            addrs.push(*a);
            let one = ConnectionDetails {
                uri: d.uri, addrs, config: d.config, request_level: d.request_level, resolver: d.resolver, now: (d.current_time)(),
                timeout: NextTimeout { after: time::Duration::Exact(left.min(EACH)), ..d.timeout },
                current_time: d.current_time.clone(), run_connector: d.run_connector.clone(), register_shutdown: d.register_shutdown.clone(),
            };
            match self.0.connect(&one, chained.take()) { Ok(t) => return Ok(t), Err(e) => last = Some(e) }
        }
        Err(last.unwrap_or(ureq::Error::Timeout(ureq::Timeout::Connect)))
    }
}

/// Eight pictures at a time come from one site, and nothing goes out without a lock.
pub(super) fn agent() -> ureq::Agent {
    with(ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(15))).max_idle_connections_per_host(8).https_only(true).build(), DefaultResolver::default())
}
fn with(config: Config, names: impl Resolver) -> ureq::Agent {
    ureq::Agent::with_parts(config, Connector::<()>::chain((), ConnectProxyConnector::default()).chain(EachAddress::default()).chain(RustlsConnector::default()), names)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::{SocketAddr, TcpListener};
    use ureq::unversioned::resolver::ResolvedSocketAddrs;

    #[derive(Debug)]
    struct Names(Vec<SocketAddr>);
    impl Resolver for Names {
        fn resolve(&self, _: &ureq::http::Uri, _: &Config, _: NextTimeout) -> Result<ResolvedSocketAddrs, ureq::Error> {
            let mut all = ArrayVec::from_fn(|_| self.0[0]);
            for a in &self.0 { all.push(*a); }
            Ok(all)
        }
    }

    #[test]
    fn a_dead_address_gives_way_to_the_next_one() {
        let live = TcpListener::bind("127.0.0.1:0").unwrap();
        let here = live.local_addr().unwrap();
        std::thread::spawn(move || for s in live.incoming() {
            let mut s = s.unwrap();
            let (mut all, mut some) = (vec![], [0; 2048]); // the whole question, or closing would cut the answer off
            while !all.ends_with(b"\r\n\r\n") { match s.read(&mut some) { Ok(n) if n > 0 => all.extend(&some[..n]), _ => break } }
            let _ = s.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok");
        });
        // Addresses set aside for examples: no computer has them.
        let dead = |n: u8| SocketAddr::from(([192, 0, 2, n], here.port()));
        let plain = || ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(15))).proxy(None).build();
        let start = Instant::now();
        let mut got = with(plain(), Names(vec![dead(1), dead(2), here])).get("http://pictures.test/a").call().unwrap();
        assert_eq!(got.body_mut().read_to_string().unwrap(), "ok");
        assert!(start.elapsed() < Duration::from_secs(8), "two dead ones took {:?}", start.elapsed());
        assert!(with(plain(), Names(vec![dead(1)])).get("http://pictures.test/a").call().is_err());
        assert!(agent().get("http://pictures.test/a").call().is_err(), "never without a lock");
    }
}
