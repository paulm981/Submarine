//! The fork's own tests of monitoring through a jump host (#215), kept in a
//! file of their own (#136) so a sync with the original project doesn't
//! conflict on them. The original project monitors through a jump host
//! itself now (their #494); these check it does so under the fork's rules.

use super::super::*;
use crate::ssh_test_server::{serve, TestServer};
use std::sync::atomic::Ordering;

/// A TestServer on a loopback port, as monitoring connects over TCP.
async fn listen(server: TestServer) -> u16 {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        while let Ok((socket, _)) = listener.accept().await {
            serve(server.clone(), |_| {}, socket);
        }
    });
    port
}

/// The app trusting the test servers' key for `trusted` hosts only.
fn known_hosts(trusted: &[(&str, u16)]) -> Db {
    let conn = rusqlite::Connection::open_in_memory().unwrap();
    conn.execute_batch("CREATE TABLE known_hosts (id INTEGER PRIMARY KEY AUTOINCREMENT, host TEXT, port INTEGER, fingerprint TEXT, key_type TEXT);")
        .unwrap();
    let fp = crate::ssh_manager::host_key_fingerprint(crate::ssh_test_server::host_key().public_key());
    for (host, port) in trusted {
        conn.execute(
            "INSERT INTO known_hosts (host, port, fingerprint, key_type) VALUES (?1, ?2, ?3, 'ssh-ed25519')",
            rusqlite::params![host, port, fp],
        )
        .unwrap();
    }
    Arc::new(std::sync::Mutex::new(Some(conn)))
}

fn node(host: &str, port: u16) -> NodeAuth {
    NodeAuth {
        host: host.into(),
        port,
        username: "test".into(),
        password: Some("test".into()),
        private_key: None,
        passphrase: None,
        proxy_type: "none".into(),
        proxy_host: None,
        proxy_port: None,
        via_agent: false,
        card: None,
        jump: None,
        name: None,
    }
}

/// A server to log in to, reading no known_hosts file of the user's.
fn target(auth: NodeAuth) -> Target {
    Target { auth, agent: AgentConfig::default(), known_hosts_files: Some(Vec::new()), host_key_algorithms: None }
}

/// A known_hosts file of `text`, there until the value is dropped.
struct KnownHostsFile(std::path::PathBuf);

impl KnownHostsFile {
    fn new(text: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("submarine-mon-kh-{}", rand::random::<u64>()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("known_hosts"), text).unwrap();
        Self(dir)
    }

    fn files(&self) -> Option<Vec<String>> {
        Some(vec![self.0.join("known_hosts").to_string_lossy().into_owned()])
    }
}

impl Drop for KnownHostsFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn test_key_line() -> String {
    use russh::keys::PublicKeyBase64;
    let k = crate::ssh_test_server::host_key();
    format!("{} {}", k.public_key().algorithm(), k.public_key().public_key_base64())
}

const T: Duration = Duration::from_secs(10);

#[tokio::test]
async fn monitoring_reaches_a_server_through_its_jump_host() {
    let bastion = TestServer::default();
    let behind = Arc::clone(&bastion.jump_target_received);
    let port = listen(bastion).await;
    let db = known_hosts(&[("127.0.0.1", port), ("inner.example", 22)]);
    let jump = target(node("127.0.0.1", port));
    let (session, via) = connect_for_monitor(&db, &target(node("inner.example", 22)), Some(&jump), T, false)
        .await
        .expect("a monitor session through the jump host");
    assert!(via.is_some() && !session.is_closed());
    // What the monitor sends lands on the server behind the jump host.
    let channel = session.channel_open_session().await.unwrap();
    channel.data(&b"ping"[..]).await.unwrap();
    tokio::time::timeout(T, async {
        while behind.load(Ordering::SeqCst) < 4 {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("the bytes must reach the server behind the jump host");
}

#[tokio::test]
async fn monitoring_refuses_channels_the_server_opens() {
    let server = TestServer::default();
    let back = Arc::clone(&server.opened_back);
    let port = listen(server).await;
    let db = known_hosts(&[("127.0.0.1", port)]);
    let (session, _) = connect_for_monitor(&db, &target(node("127.0.0.1", port)), None, T, false).await.expect("a monitor session");
    let channel = session.channel_open_session().await.unwrap();
    channel.exec(true, "open-back").await.unwrap();
    let tries = tokio::time::timeout(T, async {
        loop {
            let tries = back.lock().unwrap().clone();
            if !tries.is_empty() {
                return tries;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .expect("the server's attempts must finish");
    assert_eq!(tries.len(), 7);
    let accepted: Vec<_> = tries.iter().filter(|(_, ok)| *ok).map(|(kind, _)| *kind).collect();
    assert!(accepted.is_empty(), "accepted: {accepted:?}");
    assert!(!session.is_closed(), "refusing them keeps the session up");
}

#[tokio::test]
async fn an_untrusted_server_behind_the_jump_host_is_refused() {
    let port = listen(TestServer::default()).await;
    let db = known_hosts(&[("127.0.0.1", port)]);
    let err = connect_for_monitor(&db, &target(node("inner.example", 22)), Some(&target(node("127.0.0.1", port))), T, false)
        .await
        .err()
        .expect("an unknown host key behind the jump host must be refused")
        .message;
    assert!(!err.starts_with("Jump host"), "the server's own key failed, not the jump host's: {err}");
}

#[tokio::test]
async fn an_untrusted_jump_host_is_refused() {
    let port = listen(TestServer::default()).await;
    let db = known_hosts(&[("inner.example", 22)]);
    let err = connect_for_monitor(&db, &target(node("inner.example", 22)), Some(&target(node("127.0.0.1", port))), T, false)
        .await
        .err()
        .expect("an unknown jump host key must be refused")
        .message;
    assert!(err.starts_with("Jump host 127.0.0.1"), "{err}");
}

// A key the app trusts but known_hosts marks @revoked is refused by the
// monitor too, for the server and for its jump host.
#[tokio::test]
async fn monitoring_refuses_a_revoked_key() {
    let port = listen(TestServer::default()).await;
    let db = known_hosts(&[("127.0.0.1", port), ("inner.example", 22)]);
    let revoked = KnownHostsFile::new(&format!("@revoked * {}\n", test_key_line()));
    let mut direct = target(node("127.0.0.1", port));
    assert!(connect_for_monitor(&db, &direct, None, T, false).await.is_ok(), "trusted, not revoked");
    direct.known_hosts_files = revoked.files();
    assert!(connect_for_monitor(&db, &direct, None, T, false).await.is_err(), "revoked");

    let err = connect_for_monitor(&db, &target(node("inner.example", 22)), Some(&direct), T, false)
        .await
        .err()
        .expect("a revoked jump host key must be refused")
        .message;
    assert!(err.starts_with("Jump host 127.0.0.1"), "{err}");
}

// known_hosts can't override the key the app trusts for a server
// (trust_policy::app_first): listed there, but another key on file here, the
// monitor stays out, as a terminal would ask.
#[tokio::test]
async fn a_key_known_hosts_lists_doesnt_override_the_apps() {
    let port = listen(TestServer::default()).await;
    let db = known_hosts(&[]);
    let listed = KnownHostsFile::new(&format!("[127.0.0.1]:{port} {}\n", test_key_line()));
    let mut t = target(node("127.0.0.1", port));
    t.known_hosts_files = listed.files();
    assert!(connect_for_monitor(&db, &t, None, T, false).await.is_ok(), "listed, nothing on file here");
    let db2 = known_hosts(&[]);
    db2.lock()
        .unwrap()
        .as_ref()
        .unwrap()
        .execute("INSERT INTO known_hosts (host, port, fingerprint, key_type) VALUES ('127.0.0.1', ?1, 'OTHER', 'ssh-ed25519')", [port])
        .unwrap();
    let err = connect_for_monitor(&db2, &t, None, T, false).await.err().expect("the app trusts another key").message;
    assert!(err.contains("another host key than the one trusted"), "{err}");
}

/// A TestServer that also shows a host certificate for its key, signed
/// by `ca` for 127.0.0.1.
async fn listen_with_certificate(ca: &russh::keys::PrivateKey) -> u16 {
    use russh::keys::ssh_key::certificate::{Builder, CertType};
    let host_key = crate::ssh_test_server::host_key();
    let now = crate::trust_policy::now();
    let mut b = Builder::new_with_random_nonce(&mut rand::rng(), host_key.public_key(), now - 60, now + 3600).unwrap();
    b.cert_type(CertType::Host).unwrap();
    b.valid_principal("127.0.0.1").unwrap();
    let cert = b.sign(ca).unwrap();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move {
        while let Ok((socket, _)) = listener.accept().await {
            let cert = cert.clone();
            serve(TestServer::default(), move |c| c.certificates = vec![cert], socket);
        }
    });
    port
}

// A server showing a host certificate is checked by the CA known_hosts
// trusts for it (the original project's rule now); a revoked CA is refused,
// and so is a good certificate whose key isn't the one the app trusts.
#[tokio::test]
async fn monitoring_checks_a_host_certificate() {
    use russh::keys::PublicKeyBase64;
    let ca = russh::keys::PrivateKey::random(&mut rand::rng(), russh::keys::Algorithm::Ed25519).unwrap();
    let ca_line = format!("{} {}", ca.public_key().algorithm(), ca.public_key().public_key_base64());
    let port = listen_with_certificate(&ca).await;
    let trusted_ca = KnownHostsFile::new(&format!("@cert-authority 127.0.0.1 {ca_line}\n"));
    let mut t = target(node("127.0.0.1", port));
    t.known_hosts_files = trusted_ca.files();
    assert!(connect_for_monitor(&known_hosts(&[]), &t, None, T, false).await.is_ok(), "signed by a trusted CA");
    assert!(connect_for_monitor(&known_hosts(&[("127.0.0.1", port)]), &t, None, T, false).await.is_ok(), "and the key in it on file");
    let other = known_hosts(&[]);
    other
        .lock()
        .unwrap()
        .as_ref()
        .unwrap()
        .execute("INSERT INTO known_hosts (host, port, fingerprint, key_type) VALUES ('127.0.0.1', ?1, 'OTHER', 'ssh-ed25519')", [port])
        .unwrap();
    assert!(connect_for_monitor(&other, &t, None, T, false).await.is_err(), "the app trusts another key");

    let revoked = KnownHostsFile::new(&format!("@cert-authority 127.0.0.1 {ca_line}\n@revoked * {ca_line}\n"));
    t.known_hosts_files = revoked.files();
    assert!(connect_for_monitor(&known_hosts(&[("127.0.0.1", port)]), &t, None, T, false).await.is_err(), "a revoked CA");
}

/// An ssh-agent on a unix socket holding `keys`, as `IdentityAgent` names
/// one, and its count of connections (the one that loads the keys included).
#[cfg(unix)]
async fn agent_socket(keys: &[russh::keys::PrivateKey]) -> (String, Arc<std::sync::atomic::AtomicUsize>) {
    let dir = std::env::temp_dir().join(format!("submarine-mon-agent-{}", rand::random::<u64>()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("agent.sock").to_string_lossy().into_owned();
    let listener = tokio::net::UnixListener::bind(&path).unwrap();
    let opened = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let count = Arc::clone(&opened);
    let conns = futures::stream::unfold(listener, move |l| {
        let count = Arc::clone(&count);
        async move {
            let next = l.accept().await.map(|(s, _)| {
                count.fetch_add(1, Ordering::SeqCst);
                s
            });
            Some((next, l))
        }
    });
    tokio::spawn(russh::keys::agent::server::serve(Box::pin(conns), ()));
    let mut client = russh::keys::agent::client::AgentClient::connect_uds(&path).await.unwrap();
    for k in keys {
        client.add_identity(k, &[]).await.unwrap();
    }
    (path, opened)
}

fn nothing_saved(mut n: NodeAuth) -> NodeAuth {
    n.password = None;
    n
}

#[cfg(unix)]
fn with_agent(auth: NodeAuth, path: &str) -> Target {
    let mut t = target(auth);
    t.agent = AgentConfig { identity_agent: Some(crate::ssh_config::IdentityAgent::At(path.into())), identities_only: false };
    t
}

// The ssh-agent through a jump host (the original project's #361, #275):
// each hop with nothing saved logs in with the agent's keys, as a terminal's
// hops do, and only with "Use keys from an ssh-agent" on. Agent on: the jump
// host logs in with the agent's key, then the server behind it is offered
// the agent's keys too (it takes only a password, so it turns them down, and
// says so). Agent off: neither hop asks the agent, and no server is contacted.
#[cfg(unix)]
#[tokio::test]
async fn a_jumped_node_with_nothing_saved_is_offered_the_agents_keys_on_both_hops() {
    let key = crate::agent_auth::tests::key(7);
    let (path, agent_conns) = agent_socket(std::slice::from_ref(&key)).await;
    let bastion = TestServer::accepting_key(Some(key.public_key().clone()), false);
    let offers = Arc::clone(&bastion.pk_offers);
    let port = listen(bastion).await;
    let db = known_hosts(&[("127.0.0.1", port), ("inner.example", 22)]);
    let jump = with_agent(nothing_saved(node("127.0.0.1", port)), &path);
    let behind_bare = with_agent(nothing_saved(node("inner.example", 22)), &path);
    let behind_saved = with_agent(node("inner.example", 22), &path);

    let before = agent_conns.load(Ordering::SeqCst);
    let off = connect_for_monitor(&db, &behind_saved, Some(&jump), T, false).await.err().expect("nothing to log in with");
    assert_eq!(off.message, format!("Jump host 127.0.0.1: {NO_SAVED_LOGIN}"));
    assert_eq!(agent_conns.load(Ordering::SeqCst), before, "the agent isn't asked");
    assert_eq!(offers.load(Ordering::SeqCst), 0, "no server is contacted");

    // The jump host by the agent, the server behind it by its saved password.
    let (session, via) = connect_for_monitor(&db, &behind_saved, Some(&jump), T, true).await.expect("logged in through the jump host");
    assert!(via.is_some() && !session.is_closed());
    assert_eq!(agent_conns.load(Ordering::SeqCst), before + 1, "the agent is asked for the jump host only");
    let jump_offers = offers.load(Ordering::SeqCst);
    assert!(jump_offers >= 1);

    // Both by the agent: the jump host logs in, and the server behind it is
    // offered the agent's key.
    let err = connect_for_monitor(&db, &behind_bare, Some(&jump), T, true).await.err().expect("the server behind takes no key");
    assert!(err.message.starts_with("The server didn't accept the keys from the agent set by IdentityAgent"), "{err:?}");
    assert!(!err.agent_unsigned);
    assert_eq!(agent_conns.load(Ordering::SeqCst), before + 3, "the agent is asked for each hop");
    assert!(offers.load(Ordering::SeqCst) > jump_offers, "the jump host logged in with the agent's key again");
    let _ = std::fs::remove_file(&path);
}
