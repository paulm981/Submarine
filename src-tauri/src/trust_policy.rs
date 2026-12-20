//! The fork's rules for what `~/.ssh/known_hosts` and the key files of
//! `~/.ssh/config` may do (#43, after the original project's #170), kept out
//! of the original project's code, which calls in here from one-line hooks.
//!
//! - The app's own trusted keys (in the vault) win (`app_first`). known_hosts
//!   can only answer the first-time question, never the changed-key warning.
//!   The original project's check (`ssh_manager::check_host_key`, their #494)
//!   does the rest as the fork did: a key marked `@revoked` there is always
//!   refused, and other keys it lists for the host bring the changed-key
//!   warning (D3).
//! - A plain key known_hosts vouches for, with nothing on file here, is saved
//!   to the app's trusted keys when a terminal connects
//!   (`ssh_manager::pin_vouched_key`, D4), so the warning knows it from then on.

use crate::known_hosts::{HostTrust, Verdict};
use crate::ssh_manager::{host_key_fingerprint, HostKeyCheck, HostKeyVerdict};
use russh::keys::{Certificate, PublicKey, PublicKeyOrCertificate};

/// The fork's rule on top of the original project's host-key check
/// (`ssh_manager::check_host_key`, which calls this first): the app's own
/// trusted keys win. known_hosts vouching for a key, by listing it or by a
/// certificate from a CA it trusts, answers only the first-time question:
/// when the app trusts another key for the server, it's the changed-key
/// warning, as when known_hosts says nothing (D1, D3). And keys on file that
/// can't be read, or no profile open, refuse the key rather than ask as if it
/// were the first time. None: the original project's check decides.
pub(crate) fn app_first(
    db: &std::sync::Mutex<Option<rusqlite::Connection>>,
    trust: Option<&HostTrust>,
    host: &str,
    port: u16,
    offered: &PublicKeyOrCertificate,
) -> Option<HostKeyCheck> {
    let (key, certificate) = match offered {
        PublicKeyOrCertificate::Certificate(cert) => (PublicKey::from(cert.public_key().clone()), true),
        PublicKeyOrCertificate::PublicKey { key, .. } => (key.clone(), false),
    };
    let on_file = match crate::ssh_manager::keys_on_file(db, host, port, &host_key_fingerprint(&key)) {
        Ok(on_file) => on_file,
        Err(why) => return Some(HostKeyCheck::Refused(why)),
    };
    match (on_file, trust.map(|t| t.check(offered))) {
        (HostKeyVerdict::Changed { prior }, Some(Verdict::Trusted(why))) => {
            let note = if certificate {
                format!(
                    "The server showed a certificate signed by a CA your known_hosts trusts ({why}), \
                     but the key in it isn't the one this app trusts for the server."
                )
            } else {
                "~/.ssh/known_hosts lists this key, but the key this app trusts for the server is a different one: \
                 the app's warning stands."
                    .to_string()
            };
            Some(HostKeyCheck::Ask { changed: true, prior, note: Some(note) })
        }
        _ => None,
    }
}

/// Whether a client certificate (CertificateFile, `<key>-cert.pub`) is
/// worth offering at `now`: one that has expired or isn't valid yet would
/// only be turned down. `Err` says why, for the log.
pub(crate) fn client_certificate_usable(cert: &Certificate, now: u64) -> Result<(), String> {
    if now < cert.valid_after() {
        return Err("isn't valid yet".into());
    }
    if now >= cert.valid_before() {
        return Err("has expired".into());
    }
    Ok(())
}

/// `client_certificate_usable` now, with a log line for one that isn't
/// (`path`: where it was read from). For `retain` (#43, D6).
pub(crate) fn offer_client_certificate(path: &str, cert: &Certificate, log: impl FnOnce(&str)) -> bool {
    match client_certificate_usable(cert, now()) {
        Ok(()) => true,
        Err(why) => {
            log(&format!("The certificate {path} {why}; skipped. Renew it (with tsh login, for Teleport) to use it."));
            false
        }
    }
}

/// After `HostKeyAlgorithms` from ~/.ssh/config (#170) has had its say, the
/// kinds of host key the app trusts for the host are still asked for first,
/// as without it (`prefer_known_host_keys`): a list that put another kind
/// first would make a server with several keys show one the app doesn't
/// know, and the changed-key warning would follow. A list that leaves the
/// trusted kind out entirely is logged.
pub(crate) fn keep_known_kinds_first(
    db: &std::sync::Mutex<Option<rusqlite::Connection>>,
    host: &str,
    port: u16,
    preferred: &mut russh::Preferred,
    log: &mut Vec<String>,
) {
    let families = match db.lock() {
        Ok(guard) => guard.as_ref().map(|c| crate::ssh_manager::known_host_families(c, host, port)).unwrap_or_default(),
        Err(_) => Vec::new(),
    };
    keep_kinds_first(preferred, &families, log);
}

fn keep_kinds_first(preferred: &mut russh::Preferred, families: &[String], log: &mut Vec<String>) {
    crate::prefer_known_host_keys(preferred, families);
    let asked: Vec<String> = preferred.key.iter().map(|a| crate::ssh_manager::key_type_family(a.as_str())).collect();
    let missing: Vec<&str> = families.iter().filter(|f| !asked.contains(f)).map(String::as_str).collect();
    if !missing.is_empty() {
        log.push(format!(
            "~/.ssh/config: HostKeyAlgorithms leaves out the kind of host key this app trusts for this server ({}); \
             another kind of key from it will get the changed-key warning.",
            missing.join(", ")
        ));
    }
}

/// Seconds since the epoch.
pub(crate) fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use russh::keys::ssh_key::certificate::{Builder, CertType};
    use russh::keys::{Algorithm, PrivateKey, PublicKeyBase64};

    fn key() -> PrivateKey {
        PrivateKey::random(&mut rand::rng(), Algorithm::Ed25519).unwrap()
    }

    fn line(k: &PublicKey) -> String {
        format!("{} {}", k.algorithm(), k.public_key_base64())
    }

    /// What a known_hosts file of `text` says about host:port, read the way a
    /// connection reads it (known_hosts::for_host).
    async fn known_hosts(text: &str, host: &str, port: u16) -> HostTrust {
        let dir = std::env::temp_dir().join(format!("submarine-kh-{}", rand::random::<u64>()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("known_hosts");
        std::fs::write(&file, text).unwrap();
        let trust = crate::known_hosts::for_host(Some(vec![file.to_string_lossy().into_owned()]), host, port).await;
        let _ = std::fs::remove_dir_all(&dir);
        trust.expect("the file is read")
    }

    fn hashed(name: &str) -> String {
        use base64::Engine;
        use hmac::{Hmac, KeyInit, Mac};
        let salt = b"0123456789abcdefghij";
        let mut mac = <Hmac<sha1::Sha1> as KeyInit>::new_from_slice(salt).unwrap();
        mac.update(name.as_bytes());
        let b64 = base64::engine::general_purpose::STANDARD;
        format!("|1|{}|{}", b64.encode(salt), b64.encode(mac.finalize().into_bytes()))
    }

    /// What the app's own trusted keys say about the offered key.
    #[derive(Clone, Copy)]
    enum OnFile {
        New,
        Known,
        Changed,
    }

    /// The one host-key check (ssh_manager::check_host_key), with the app's
    /// trusted keys for host:port as `on_file` says.
    fn check(on_file: OnFile, trust: Option<&HostTrust>, host: &str, port: u16, offered: &PublicKeyOrCertificate) -> HostKeyCheck {
        let conn = rusqlite::Connection::open_in_memory().unwrap();
        conn.execute_batch(&crate::fork_hooks::app_table("known_hosts")).unwrap();
        let inner = match offered {
            PublicKeyOrCertificate::Certificate(c) => PublicKey::from(c.public_key().clone()),
            PublicKeyOrCertificate::PublicKey { key, .. } => key.clone(),
        };
        let fp = match on_file {
            OnFile::New => None,
            OnFile::Known => Some(host_key_fingerprint(&inner)),
            OnFile::Changed => Some("OLDFP".to_string()),
        };
        if let Some(fp) = fp {
            conn.execute(
                "INSERT INTO known_hosts (host, port, fingerprint, key_type) VALUES (?1, ?2, ?3, 'ssh-ed25519')",
                rusqlite::params![host, port, fp],
            )
            .unwrap();
        }
        crate::ssh_manager::check_host_key(&std::sync::Mutex::new(Some(conn)), trust, host, port, offered)
    }

    fn plain(k: &PublicKey) -> PublicKeyOrCertificate {
        PublicKeyOrCertificate::from(k.clone())
    }

    fn trusted(c: &HostKeyCheck) -> bool {
        matches!(c, HostKeyCheck::Trusted { .. })
    }

    #[tokio::test]
    async fn a_listed_key_answers_only_the_first_time_question() {
        let k = key();
        let pk = plain(k.public_key());
        let l = line(k.public_key());
        // Plain, hashed, [host]:port and negated entries, as OpenSSH reads them.
        for (text, host, port) in [
            (format!("db.example.com,10.0.0.5 {l}\n"), "db.example.com", 22),
            (format!("{} {l}\n", hashed("db.example.com")), "db.example.com", 22),
            (format!("{} {l}\n", hashed("[db.example.com]:2222")), "db.example.com", 2222),
            (format!("[db.example.com]:2222 {l}\n"), "db.example.com", 2222),
            (format!("*.example.com,!bad.example.com {l}\n"), "db.example.com", 22),
        ] {
            let t = known_hosts(&text, host, port).await;
            assert!(trusted(&check(OnFile::New, Some(&t), host, port, &pk)), "{text}");
            assert!(trusted(&check(OnFile::Known, Some(&t), host, port, &pk)), "{text}");
        }
        // Not for another port, nor a negated name: the usual first-time question.
        let first_time = |c: HostKeyCheck| matches!(c, HostKeyCheck::Ask { changed: false, ref prior, .. } if prior.is_empty());
        let t = known_hosts(&format!("db.example.com {l}\n"), "db.example.com", 2222).await;
        assert!(first_time(check(OnFile::New, Some(&t), "db.example.com", 2222, &pk)));
        let t = known_hosts(&format!("*.example.com,!bad.example.com {l}\n"), "bad.example.com", 22).await;
        assert!(first_time(check(OnFile::New, Some(&t), "bad.example.com", 22, &pk)));
        // No known_hosts at all (the switch off): as before.
        assert!(first_time(check(OnFile::New, None, "db.example.com", 22, &pk)));
    }

    #[tokio::test]
    async fn a_changed_key_is_never_trusted_because_known_hosts_lists_it() {
        let k = key();
        let t = known_hosts(&format!("db.example.com {}\n", line(k.public_key())), "db.example.com", 22).await;
        match check(OnFile::Changed, Some(&t), "db.example.com", 22, &plain(k.public_key())) {
            HostKeyCheck::Ask { changed: true, prior, note: Some(note) } => {
                assert_eq!(prior, vec!["OLDFP (ssh-ed25519)".to_string()]);
                assert!(note.contains("warning stands"), "{note}");
            }
            other => panic!("the changed-key warning, not {other:?}"),
        }
    }

    // Another key of the same kind listed: the changed-key warning, showing
    // it. Only other kinds listed: the first-time question, with a note, as
    // OpenSSH asks (the original project's rule, their #494).
    #[tokio::test]
    async fn other_keys_listed_bring_the_changed_key_warning() {
        let listed = key();
        let t = known_hosts(&format!("db.example.com {}\n", line(listed.public_key())), "db.example.com", 22).await;
        match check(OnFile::New, Some(&t), "db.example.com", 22, &plain(key().public_key())) {
            HostKeyCheck::Ask { changed: true, prior, .. } => {
                assert_eq!(prior.len(), 1);
                assert!(prior[0].contains(&host_key_fingerprint(listed.public_key())), "{prior:?}");
            }
            other => panic!("the changed-key warning, not {other:?}"),
        }
        let ecdsa = PrivateKey::random(&mut rand::rng(), Algorithm::Ecdsa { curve: russh::keys::EcdsaCurve::NistP256 }).unwrap();
        assert!(matches!(
            check(OnFile::New, Some(&t), "db.example.com", 22, &plain(ecdsa.public_key())),
            HostKeyCheck::Ask { changed: false, note: Some(_), .. }
        ));
    }

    #[tokio::test]
    async fn a_revoked_key_is_refused_even_when_the_app_trusts_it() {
        let k = key();
        let l = line(k.public_key());
        let t = known_hosts(&format!("db.example.com {l}\n@revoked * {l}\n"), "db.example.com", 22).await;
        for on_file in [OnFile::Known, OnFile::New, OnFile::Changed] {
            assert!(matches!(check(on_file, Some(&t), "db.example.com", 22, &plain(k.public_key())), HostKeyCheck::Refused(_)));
        }
    }

    // Keys on file that can't be looked at refuse the key, rather than ask as
    // if it were the first time.
    #[test]
    fn no_profile_open_refuses_the_key() {
        let none = std::sync::Mutex::new(None);
        let k = key();
        assert!(matches!(
            crate::ssh_manager::check_host_key(&none, None, "db.example.com", 22, &plain(k.public_key())),
            HostKeyCheck::Refused(_)
        ));
    }

    const NOW: u64 = 1_800_000_000;

    fn cert(ca: &PrivateKey, principals: &[&str], valid: (u64, u64), kind: CertType) -> Certificate {
        let mut b = Builder::new_with_random_nonce(&mut rand::rng(), key().public_key(), valid.0, valid.1).unwrap();
        b.cert_type(kind).unwrap();
        for p in principals {
            b.valid_principal(*p).unwrap();
        }
        b.sign(ca).unwrap()
    }

    #[tokio::test]
    async fn host_certificates_are_checked_against_the_listed_ca() {
        let ca = key();
        let ca_line = format!("@cert-authority *.sublab.test {}\n", line(ca.public_key()));
        let t = known_hosts(&ca_line, "node1.sublab.test", 3022).await;
        let valid = (NOW - 3600, NOW + 3600);
        let good = cert(&ca, &["node1.sublab.test"], valid, CertType::Host);
        assert!(matches!(t.check_certificate(&good, NOW), Verdict::Trusted(_)));
        let refused = |c: &Certificate, t: &HostTrust| matches!(t.check_certificate(c, NOW), Verdict::Refused(_));
        assert!(refused(&cert(&ca, &["node2.sublab.test"], valid, CertType::Host), &t), "another name");
        assert!(refused(&cert(&ca, &["node1.sublab.test"], (NOW - 7200, NOW - 3600), CertType::Host), &t), "expired");
        assert!(refused(&cert(&ca, &["node1.sublab.test"], (NOW + 3600, NOW + 7200), CertType::Host), &t), "not yet valid");
        assert!(refused(&cert(&ca, &["node1.sublab.test"], valid, CertType::User), &t), "a user certificate");
        let revoked = known_hosts(&format!("{ca_line}@revoked * {}\n", line(ca.public_key())), "node1.sublab.test", 3022).await;
        assert!(refused(&good, &revoked), "a revoked CA");

        // Through the one check, now: a good certificate is trusted with
        // nothing on file, and with the key in it on file. When the app
        // trusts another key for the server, it's the changed-key warning,
        // as for a plain key, with the old keys and a line about the
        // certificate; a bad one is refused all the same.
        let now_valid = (now() - 3600, now() + 3600);
        let good = PublicKeyOrCertificate::from(cert(&ca, &["node1.sublab.test"], now_valid, CertType::Host));
        let at = |on_file, t: Option<&HostTrust>, c: &PublicKeyOrCertificate| check(on_file, t, "node1.sublab.test", 3022, c);
        assert!(trusted(&at(OnFile::New, Some(&t), &good)));
        assert!(trusted(&at(OnFile::Known, Some(&t), &good)));
        match at(OnFile::Changed, Some(&t), &good) {
            HostKeyCheck::Ask { changed: true, prior, note: Some(note) } => {
                assert_eq!(prior, vec!["OLDFP (ssh-ed25519)".to_string()]);
                assert!(note.contains("certificate signed by a CA your known_hosts trusts"), "{note}");
            }
            other => panic!("the changed-key warning, not {other:?}"),
        }
        for bad in [
            cert(&ca, &["node2.sublab.test"], now_valid, CertType::Host),
            cert(&ca, &["node1.sublab.test"], (1_000, 2_000), CertType::Host),
            cert(&key(), &["node1.sublab.test"], now_valid, CertType::Host),
        ] {
            assert!(matches!(at(OnFile::Changed, Some(&t), &PublicKeyOrCertificate::from(bad)), HostKeyCheck::Refused(_)));
        }
        assert!(matches!(at(OnFile::Changed, Some(&revoked), &good), HostKeyCheck::Refused(_)));
        // No CA for the host, or no known_hosts: refused.
        let elsewhere = known_hosts(&ca_line, "db.example.com", 22).await;
        assert!(matches!(at(OnFile::New, Some(&elsewhere), &good), HostKeyCheck::Refused(_)));
        assert!(matches!(at(OnFile::Changed, None, &good), HostKeyCheck::Refused(_)));
    }

    // The app trusts another key than the one in a good certificate: a
    // terminal shows the changed-key prompt with the key inside it, which it
    // saves if accepted (ssh_manager::key_shown).
    #[test]
    fn a_certificates_key_is_what_the_prompt_shows() {
        let c = cert(&key(), &["h"], (now() - 60, now() + 60), CertType::Host);
        let inner = PublicKey::from(c.public_key().clone());
        let shown = crate::ssh_manager::key_shown(&PublicKeyOrCertificate::from(c)).expect("a key to show");
        assert_eq!(host_key_fingerprint(&shown), host_key_fingerprint(&inner));
        let k = key();
        assert_eq!(crate::ssh_manager::key_shown(&plain(k.public_key())).as_ref(), Some(k.public_key()));
    }

    #[test]
    fn a_client_certificate_outside_its_window_isnt_offered() {
        let ca = key();
        assert!(client_certificate_usable(&cert(&ca, &["u"], (NOW - 10, NOW + 10), CertType::User), NOW).is_ok());
        assert_eq!(client_certificate_usable(&cert(&ca, &["u"], (NOW - 20, NOW - 10), CertType::User), NOW).unwrap_err(), "has expired");
        assert_eq!(client_certificate_usable(&cert(&ca, &["u"], (NOW + 10, NOW + 20), CertType::User), NOW).unwrap_err(), "isn't valid yet");
        // Now: an expired one is skipped with a line saying so.
        let mut said = String::new();
        let expired = cert(&ca, &["u"], (1_000, 2_000), CertType::User);
        assert!(!offer_client_certificate("~/.tsh/u-cert.pub", &expired, |m| said = m.to_string()));
        assert!(said.contains("~/.tsh/u-cert.pub has expired; skipped"), "{said}");
        let current = cert(&ca, &["u"], (now() - 60, now() + 3600), CertType::User);
        assert!(offer_client_certificate("c", &current, |_| panic!("no line for a usable one")));
    }

    #[test]
    fn host_key_algorithms_from_the_config_keep_the_trusted_kind_first() {
        let order = |p: &russh::Preferred| p.key.iter().map(|a| a.to_string()).collect::<Vec<_>>();
        let on_file = vec!["ssh-ed25519".to_string()];
        // A list that puts RSA first: the trusted Ed25519 is still asked for first.
        let mut p = crate::ssh_preferred_algorithms();
        let mut log = Vec::new();
        crate::apply_host_key_algorithms(&mut p, false, Some("rsa-sha2-512,ssh-ed25519"), &mut log);
        assert_eq!(order(&p)[0], "rsa-sha2-512");
        keep_kinds_first(&mut p, &on_file, &mut log);
        assert_eq!(order(&p), vec!["ssh-ed25519", "rsa-sha2-512"]);
        assert!(log.is_empty(), "{log:?}");
        // A list without it: said in the log.
        let mut p = crate::ssh_preferred_algorithms();
        crate::apply_host_key_algorithms(&mut p, false, Some("rsa-sha2-512"), &mut log);
        keep_kinds_first(&mut p, &on_file, &mut log);
        assert!(log.iter().any(|l| l.contains("leaves out") && l.contains("ssh-ed25519")), "{log:?}");
        // Nothing on file: the config's order stands.
        let mut p = crate::ssh_preferred_algorithms();
        crate::apply_host_key_algorithms(&mut p, false, Some("^rsa-sha2-256"), &mut Vec::new());
        keep_kinds_first(&mut p, &[], &mut Vec::new());
        assert_eq!(order(&p)[0], "rsa-sha2-256");
    }

    /// A certificate re-encoded with its CA signature labelled `alg`, as a
    /// server could send it.
    fn with_signature_algorithm(c: &Certificate, alg: russh::keys::Algorithm) -> Certificate {
        use russh::keys::ssh_encoding::Encode;
        let bytes = c.to_bytes().unwrap();
        let old = c.signature().encode_vec().unwrap();
        let new = russh::keys::ssh_key::Signature::new(alg, c.signature().as_bytes().to_vec()).unwrap().encode_vec().unwrap();
        let mut out = bytes[..bytes.len() - old.len() - 4].to_vec();
        new.encode(&mut out).unwrap();
        Certificate::from_bytes(&out).unwrap()
    }

    #[tokio::test]
    async fn host_certificates_follow_openssh_more_closely() {
        use russh::keys::ssh_key::private::RsaKeypair;
        let host = "node1.sublab.test";
        let valid = (NOW - 3600, NOW + 3600);
        // Critical options: refused.
        let ca = key();
        let t = known_hosts(&format!("@cert-authority *.sublab.test {}\n", line(ca.public_key())), host, 22).await;
        let mut b = Builder::new_with_random_nonce(&mut rand::rng(), key().public_key(), valid.0, valid.1).unwrap();
        b.cert_type(CertType::Host).unwrap();
        b.valid_principal(host).unwrap();
        b.critical_option("force-command", "true").unwrap();
        match t.check_certificate(&b.sign(&ca).unwrap(), NOW) {
            Verdict::Refused(why) => assert!(why.contains("critical options"), "{why}"),
            other => panic!("refused, not {other:?}"),
        }
        // An RSA CA: rsa-sha2-512 passes; the same certificate labelled ssh-rsa (SHA-1) doesn't.
        let rsa_ca = PrivateKey::from(RsaKeypair::random(&mut rand::rng(), 2048).unwrap());
        let t = known_hosts(&format!("@cert-authority *.sublab.test {}\n", line(rsa_ca.public_key())), host, 22).await;
        let good = cert(&rsa_ca, &[host], valid, CertType::Host);
        assert!(matches!(t.check_certificate(&good, NOW), Verdict::Trusted(_)));
        let sha1 = with_signature_algorithm(&good, russh::keys::Algorithm::Rsa { hash: None });
        match t.check_certificate(&sha1, NOW) {
            Verdict::Refused(why) => assert!(why.contains("SHA-1"), "{why}"),
            other => panic!("refused, not {other:?}"),
        }
        // No hosts named: valid for any, and the log says so.
        let ed_t = known_hosts(&format!("@cert-authority *.sublab.test {}\n", line(ca.public_key())), host, 22).await;
        let mut b = Builder::new_with_random_nonce(&mut rand::rng(), key().public_key(), valid.0, valid.1).unwrap();
        b.cert_type(CertType::Host).unwrap();
        b.all_principals_valid().unwrap();
        match ed_t.check_certificate(&b.sign(&ca).unwrap(), NOW) {
            Verdict::Trusted(why) => assert!(why.contains("names no hosts, so it's valid for any"), "{why}"),
            other => panic!("trusted, not {other:?}"),
        }
    }

    // A known_hosts file with bytes that aren't UTF-8 is still read: its
    // @revoked line still counts. A folder where a file should be is skipped.
    #[tokio::test]
    async fn a_known_hosts_file_that_isnt_utf8_still_revokes() {
        let k = key();
        let l = line(k.public_key());
        let dir = std::env::temp_dir().join(format!("submarine-kh-bytes-{}", rand::random::<u64>()));
        std::fs::create_dir_all(dir.join("a-folder")).unwrap();
        let file = dir.join("known_hosts");
        let mut bytes = b"caf\xe9.example ssh-ed25519 AAAA\n".to_vec();
        bytes.extend_from_slice(format!("@revoked * {l}\ndb.example.com {l}\n").as_bytes());
        std::fs::write(&file, bytes).unwrap();
        let files = vec![dir.join("a-folder").to_string_lossy().into_owned(), file.to_string_lossy().into_owned()];
        let t = crate::known_hosts::for_host(Some(files), "db.example.com", 22).await.expect("read");
        assert!(matches!(check(OnFile::Known, Some(&t), "db.example.com", 22, &plain(k.public_key())), HostKeyCheck::Refused(_)));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A file at `path` of `len` bytes, `text` first and the rest a hole: a
    /// sparse file, so its size is what's looked at, not written.
    fn sparse(path: &std::path::Path, text: &str, len: u64) {
        std::fs::write(path, text).unwrap();
        std::fs::OpenOptions::new().write(true).open(path).unwrap().set_len(len).unwrap();
    }

    /// A known_hosts file past known_hosts.rs's limit (MAX_FILE_BYTES, 64
    /// MiB) is skipped, not read: its lines don't count (#314).
    #[tokio::test]
    async fn a_known_hosts_file_past_its_limit_is_skipped() {
        let dir = std::env::temp_dir().join(format!("submarine-kh-big-{}", rand::random::<u64>()));
        std::fs::create_dir_all(&dir).unwrap();
        let k = key();
        let text = format!("big.example.com {}\n", line(k.public_key()));
        let file = |name: &str| dir.join(name).to_string_lossy().into_owned();
        // The same line in a small file counts.
        sparse(&dir.join("small"), &text, 4096);
        let small = crate::known_hosts::for_host(Some(vec![file("small")]), "big.example.com", 22).await.expect("read");
        assert!(matches!(small.check_key(k.public_key()), Verdict::Trusted(_)));
        sparse(&dir.join("over"), &text, 64 * 1024 * 1024 + 1);
        assert!(crate::known_hosts::for_host(Some(vec![file("over")]), "big.example.com", 22).await.is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// An ssh config file past ssh_config.rs's limit (MAX_CONFIG_BYTES, 1
    /// MiB) isn't read; one at it is (#314).
    #[test]
    fn an_ssh_config_file_past_its_limit_is_not_read() {
        use crate::ssh_config::{Env, RealEnv};
        let dir = std::env::temp_dir().join(format!("submarine-config-big-{}", rand::random::<u64>()));
        std::fs::create_dir_all(&dir).unwrap();
        let env = RealEnv { home: dir.to_string_lossy().into_owned() };
        let text = "Host big\n  HostName big.example.com\n";
        sparse(&dir.join("at"), text, 1024 * 1024);
        assert!(env.read(&dir.join("at")).is_some_and(|t| t.starts_with(text)));
        sparse(&dir.join("over"), text, 1024 * 1024 + 1);
        assert_eq!(env.read(&dir.join("over")), None);
        assert_eq!(env.read(&dir), None, "a folder");
        let _ = std::fs::remove_dir_all(&dir);
    }

    // Every hook into this file from the original project's code is where it
    // belongs (fork_hooks.rs): a merge that drops one fails here, while the
    // rule's own tests above would still pass.
    #[test]
    fn the_hooks_are_in_place() {
        use crate::fork_hooks::assert_hooks;
        assert_hooks(
            "lib.rs",
            include_str!("lib.rs"),
            &[
                ("try_config_identities", "trust_policy::offer_client_certificate(", 1),
                ("ask_for_trusted_host_keys", "trust_policy::keep_known_kinds_first(", 1),
            ],
        );
        // The one check for terminals and monitoring alike: the app's keys
        // first, then the original project's; a terminal remembers a key
        // known_hosts vouched for.
        let ssh_manager = include_str!("ssh_manager.rs");
        assert_hooks(
            "ssh_manager.rs",
            ssh_manager,
            &[
                ("check_host_key", "crate::trust_policy::app_first(", 1),
                ("check_server_key", "pin_vouched_key(self, offered);", 1),
                ("check_server_key", "key_shown(offered)", 1),
            ],
        );
        crate::fork_hooks::assert_in_order(
            "ssh_manager.rs",
            ssh_manager,
            "check_host_key",
            &["crate::trust_policy::app_first(", "trust.map(|t| t.check(offered))"],
        );
        assert_hooks("monitor.rs", include_str!("monitor.rs"), &[("check_server_key", "crate::ssh_manager::check_host_key(", 1)]);
    }
}
