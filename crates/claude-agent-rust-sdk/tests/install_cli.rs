#![cfg(all(feature = "install-cli", feature = "testing"))]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

//! The installer of the `install-cli` feature against a release host on
//! loopback: a manifest signed with the test key of
//! `tests/fixtures/install-cli`, its sidecar, and a binary.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use base64::Engine;
use claude_agent_rust_sdk::cli::CliInstaller;
use claude_agent_rust_sdk::{CLI_VERSION, ErrorKind};
use serde_json::json;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

const TEST_KEY: &[u8] = include_bytes!("fixtures/install-cli/test-signing-key.pk8");
const TEST_PUBLIC_KEY: &[u8] = include_bytes!("fixtures/install-cli/test-signing-key.spki.der");
const BINARY: &[u8] = b"#!/bin/sh\necho 'Claude Code stand-in'\n";
/// A binary of the same length as [`BINARY`] with other bytes.
const DESCRIBED: &[u8] = b"#!/bin/sh\necho 'Claude Code stand-up'\n";

/// The release platform of this build, as the release host names it.
fn platform() -> &'static str {
    if cfg!(all(
        target_os = "linux",
        target_arch = "x86_64",
        target_env = "musl"
    )) {
        "linux-x64-musl"
    } else if cfg!(all(
        target_os = "linux",
        target_arch = "aarch64",
        target_env = "musl"
    )) {
        "linux-arm64-musl"
    } else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        "linux-x64"
    } else if cfg!(all(target_os = "linux", target_arch = "aarch64")) {
        "linux-arm64"
    } else if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        "darwin-arm64"
    } else if cfg!(all(target_os = "macos", target_arch = "x86_64")) {
        "darwin-x64"
    } else if cfg!(all(windows, target_arch = "aarch64")) {
        "win32-arm64"
    } else {
        "win32-x64"
    }
}

fn binary_name() -> &'static str {
    if cfg!(windows) {
        "claude.exe"
    } else {
        "claude"
    }
}

fn sha256(bytes: &[u8]) -> String {
    ring::digest::digest(&ring::digest::SHA256, bytes)
        .as_ref()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// A manifest for `CLI_VERSION` whose entry for this platform gives the
/// digest of `binary`.
fn manifest_for(binary: &[u8]) -> Vec<u8> {
    serde_json::to_vec_pretty(&json!({
        "version": CLI_VERSION,
        "platforms": {
            platform(): {"binary": binary_name(), "checksum": sha256(binary), "size": binary.len()},
        },
    }))
    .unwrap()
}

/// The sidecar the release host publishes beside `manifest`, signed with
/// the test key as the CLI's updater expects: RSASSA-PKCS1-v1_5 with
/// SHA-512 over the context prefix and the manifest bytes.
fn sidecar_for(manifest: &[u8]) -> Vec<u8> {
    let key = ring::signature::RsaKeyPair::from_pkcs8(TEST_KEY).unwrap();
    let mut signature = vec![0; key.public().modulus_len()];
    let signed = [b"claude-code-manifest-v1\0".as_slice(), manifest].concat();
    key.sign(
        &ring::signature::RSA_PKCS1_SHA512,
        &ring::rand::SystemRandom::new(),
        &signed,
        &mut signature,
    )
    .unwrap();
    serde_json::to_vec(&json!({
        "schema": 1,
        "algorithm": "RSASSA-PKCS1-v1_5-SHA512",
        "signature": base64::engine::general_purpose::STANDARD.encode(signature),
        "publicKeySha256": sha256(TEST_PUBLIC_KEY),
    }))
    .unwrap()
}

/// What the host answers on one path.
#[derive(Clone)]
enum Route {
    Body(Vec<u8>),
    /// Announces the whole body and closes the connection halfway.
    Truncated(Vec<u8>),
}

/// A release host on loopback that records the paths it was asked for.
struct Host {
    base: String,
    requests: Arc<Mutex<Vec<String>>>,
}

impl Host {
    async fn start(routes: HashMap<String, Route>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}/releases", listener.local_addr().unwrap());
        let requests = Arc::new(Mutex::new(Vec::new()));
        let recorded = Arc::clone(&requests);
        let routes = Arc::new(routes);
        tokio::spawn(async move {
            loop {
                let Ok((mut stream, _)) = listener.accept().await else {
                    return;
                };
                let routes = Arc::clone(&routes);
                let recorded = Arc::clone(&recorded);
                tokio::spawn(async move {
                    let mut request = Vec::new();
                    let mut buffer = [0_u8; 1024];
                    while !request.windows(4).any(|window| window == b"\r\n\r\n") {
                        match stream.read(&mut buffer).await {
                            Ok(0) | Err(_) => return,
                            Ok(read) => request.extend_from_slice(&buffer[..read]),
                        }
                    }
                    let request = String::from_utf8_lossy(&request);
                    let path = request
                        .split_whitespace()
                        .nth(1)
                        .unwrap_or_default()
                        .trim_start_matches("/releases")
                        .to_owned();
                    recorded.lock().unwrap().push(path.clone());
                    let (status, body, cut) = match routes.get(&path) {
                        Some(Route::Body(body)) => ("200 OK", body.clone(), None),
                        Some(Route::Truncated(body)) => {
                            ("200 OK", body.clone(), Some(body.len() / 2))
                        }
                        None => ("404 Not Found", b"not found".to_vec(), None),
                    };
                    let head = format!(
                        "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        body.len()
                    );
                    let _ = stream.write_all(head.as_bytes()).await;
                    let _ = stream.write_all(&body[..cut.unwrap_or(body.len())]).await;
                    let _ = stream.shutdown().await;
                });
            }
        });
        Self { base, requests }
    }

    /// A host serving `manifest`, `sidecar` (when given) and `binary` for
    /// this platform.
    async fn release(manifest: Vec<u8>, sidecar: Option<Vec<u8>>, binary: Route) -> Self {
        let release = format!("/{CLI_VERSION}");
        let mut routes = HashMap::new();
        routes.insert(format!("{release}/manifest.json"), Route::Body(manifest));
        if let Some(sidecar) = sidecar {
            routes.insert(
                format!("{release}/manifest.json.raw-sig.json"),
                Route::Body(sidecar),
            );
        }
        routes.insert(
            format!("{release}/{}/{}", platform(), binary_name()),
            binary,
        );
        Self::start(routes).await
    }

    /// A host serving a correctly signed release of `BINARY`.
    async fn signed() -> Self {
        let manifest = manifest_for(BINARY);
        let sidecar = sidecar_for(&manifest);
        Self::release(manifest, Some(sidecar), Route::Body(BINARY.to_vec())).await
    }

    fn installer(&self, directory: &Path) -> CliInstaller {
        CliInstaller::new()
            .download_base(&self.base)
            .install_dir(directory)
            .manifest_public_key(TEST_PUBLIC_KEY)
    }

    fn requests(&self) -> Vec<String> {
        self.requests.lock().unwrap().clone()
    }

    fn binary_requests(&self) -> usize {
        self.requests()
            .iter()
            .filter(|path| path.ends_with(&format!("/{}", binary_name())))
            .count()
    }
}

/// The files of the release directory, temporary ones included.
fn files_in(directory: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(directory)
        .map(|entries| entries.map(|entry| entry.unwrap().path()).collect())
        .unwrap_or_default()
}

#[tokio::test]
async fn the_signed_release_is_installed_in_its_versioned_directory() {
    let host = Host::signed().await;
    let directory = tempfile::tempdir().unwrap();
    let installed = host.installer(directory.path()).install().await.unwrap();

    let expected = directory.path().join(CLI_VERSION).join(binary_name());
    assert_eq!(installed, expected);
    assert_eq!(std::fs::read(&installed).unwrap(), BINARY);
    let version =
        std::fs::read_to_string(directory.path().join(CLI_VERSION).join("claude.version")).unwrap();
    assert_eq!(version.trim(), CLI_VERSION);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&installed).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o755);
    }
    let mut files = files_in(&directory.path().join(CLI_VERSION));
    files.sort();
    assert_eq!(files.len(), 2, "{files:?}");
}

/// The binary requested is the one of the build target's platform: the
/// Linux job of the CI matrix asks for `linux-x64`, the macOS job for
/// `darwin-arm64` or `darwin-x64`, the Windows job for `win32-x64`.
#[tokio::test]
async fn the_binary_requested_is_the_one_of_the_build_target() {
    let host = Host::signed().await;
    let directory = tempfile::tempdir().unwrap();
    host.installer(directory.path()).install().await.unwrap();
    let binary = host
        .requests()
        .into_iter()
        .find(|path| path.ends_with(&format!("/{}", binary_name())))
        .unwrap();
    #[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
    assert_eq!(binary, format!("/{CLI_VERSION}/linux-x64/claude"));
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    assert_eq!(binary, format!("/{CLI_VERSION}/darwin-arm64/claude"));
    #[cfg(all(target_os = "macos", target_arch = "x86_64"))]
    assert_eq!(binary, format!("/{CLI_VERSION}/darwin-x64/claude"));
    #[cfg(all(windows, target_arch = "x86_64"))]
    assert_eq!(binary, format!("/{CLI_VERSION}/win32-x64/claude.exe"));
    assert!(binary.contains(platform()), "{binary}");
}

#[tokio::test]
async fn a_binary_that_does_not_match_its_digest_is_refused_and_removed() {
    let manifest = manifest_for(DESCRIBED);
    let sidecar = sidecar_for(&manifest);
    let host = Host::release(manifest, Some(sidecar), Route::Body(BINARY.to_vec())).await;
    let directory = tempfile::tempdir().unwrap();
    let error = host
        .installer(directory.path())
        .install()
        .await
        .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::CliInstall);
    let message = error.to_string();
    assert!(message.contains(&sha256(DESCRIBED)), "{message}");
    assert!(message.contains(&sha256(BINARY)), "{message}");
    assert_eq!(
        files_in(&directory.path().join(CLI_VERSION)),
        Vec::<PathBuf>::new()
    );
}

#[tokio::test]
async fn a_manifest_without_this_platform_is_refused_naming_it() {
    let manifest = serde_json::to_vec(&json!({
        "version": CLI_VERSION,
        "platforms": {"plan9-mips": {"checksum": sha256(BINARY)}},
    }))
    .unwrap();
    let sidecar = sidecar_for(&manifest);
    let host = Host::release(manifest, Some(sidecar), Route::Body(BINARY.to_vec())).await;
    let directory = tempfile::tempdir().unwrap();
    let error = host
        .installer(directory.path())
        .install()
        .await
        .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::CliInstall);
    assert!(error.to_string().contains(platform()), "{error}");
    assert_eq!(host.binary_requests(), 0);
}

#[tokio::test]
async fn a_plain_http_base_off_loopback_is_refused_before_any_request() {
    let host = Host::signed().await;
    let directory = tempfile::tempdir().unwrap();
    for base in [
        "http://downloads.example.com/releases",
        "ftp://127.0.0.1/releases",
    ] {
        let error = host
            .installer(directory.path())
            .download_base(base)
            .install()
            .await
            .unwrap_err();
        assert_eq!(error.kind(), ErrorKind::Config, "{base}");
        assert!(error.to_string().contains(base), "{error}");
    }
    let error = host
        .installer(directory.path())
        .download_base("not a url")
        .install()
        .await
        .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::Config);
    assert_eq!(host.requests(), Vec::<String>::new());
    assert_eq!(files_in(directory.path()), Vec::<PathBuf>::new());
}

/// A credential in the download base never reaches an error message: the
/// base is refused without being quoted.
#[tokio::test]
async fn a_download_base_holding_a_credential_is_refused_without_quoting_it() {
    let host = Host::signed().await;
    let directory = tempfile::tempdir().unwrap();
    let with_credential = host
        .base
        .replace("http://", "http://mirror-user:s3cret-token@");
    for base in [with_credential.as_str(), "http://user:s3cret-token@[bad"] {
        let error = host
            .installer(directory.path())
            .download_base(base)
            .install()
            .await
            .unwrap_err();
        assert_eq!(error.kind(), ErrorKind::Config);
        assert!(!format!("{error:?}").contains("s3cret-token"), "{error:?}");
    }
    assert_eq!(host.requests(), Vec::<String>::new());
}

/// A host that sends more than the manifest's `size` is cut off as the
/// bytes arrive, before the digest is checked, and nothing is left.
#[tokio::test]
async fn a_binary_longer_than_the_manifest_says_is_cut_off_and_removed() {
    let mut manifest: serde_json::Value = serde_json::from_slice(&manifest_for(BINARY)).unwrap();
    manifest["platforms"][platform()]["size"] = json!(8);
    let manifest = serde_json::to_vec(&manifest).unwrap();
    let sidecar = sidecar_for(&manifest);
    let host = Host::release(manifest, Some(sidecar), Route::Body(BINARY.to_vec())).await;
    let directory = tempfile::tempdir().unwrap();
    let error = host
        .installer(directory.path())
        .install()
        .await
        .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::CliInstall);
    assert!(
        error.to_string().contains("more than the 8 bytes"),
        "{error}"
    );
    assert_eq!(
        files_in(&directory.path().join(CLI_VERSION)),
        Vec::<PathBuf>::new()
    );
}

/// A manifest larger than any real one is refused before it fills memory.
#[tokio::test]
async fn an_oversized_manifest_is_refused() {
    let manifest = vec![b' '; (1 << 20) + 1];
    let host = Host::release(manifest, None, Route::Body(BINARY.to_vec())).await;
    let directory = tempfile::tempdir().unwrap();
    let error = host
        .installer(directory.path())
        .install()
        .await
        .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::CliInstall);
    assert!(error.to_string().contains("more than the"), "{error}");
    assert_eq!(host.binary_requests(), 0);
}

#[tokio::test]
async fn a_download_cut_in_the_middle_leaves_no_partial_file() {
    let manifest = manifest_for(BINARY);
    let sidecar = sidecar_for(&manifest);
    let host = Host::release(manifest, Some(sidecar), Route::Truncated(BINARY.to_vec())).await;
    let directory = tempfile::tempdir().unwrap();
    let error = host
        .installer(directory.path())
        .install()
        .await
        .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::CliInstall, "{error:?}");
    assert_eq!(
        files_in(&directory.path().join(CLI_VERSION)),
        Vec::<PathBuf>::new()
    );
}

#[tokio::test]
async fn an_install_in_place_is_kept_without_downloading_the_binary_again() {
    let host = Host::signed().await;
    let directory = tempfile::tempdir().unwrap();
    let first = host.installer(directory.path()).install().await.unwrap();
    let second = host.installer(directory.path()).install().await.unwrap();
    assert_eq!(first, second);
    assert_eq!(host.binary_requests(), 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn two_installs_at_once_end_with_one_complete_binary() {
    let host = Host::signed().await;
    let directory = tempfile::tempdir().unwrap();
    let installer = host.installer(directory.path());
    let (first, second) = tokio::join!(installer.install(), installer.install());
    let (first, second) = (first.unwrap(), second.unwrap());
    assert_eq!(first, second);
    assert_eq!(std::fs::read(&first).unwrap(), BINARY);
    assert_eq!(files_in(&directory.path().join(CLI_VERSION)).len(), 2);
}

#[tokio::test]
async fn a_manifest_changed_after_signing_is_refused_before_the_binary_is_requested() {
    let manifest = manifest_for(BINARY);
    let sidecar = sidecar_for(&manifest);
    let mut changed = manifest.clone();
    let last = changed.len() - 1;
    changed.insert(last, b' ');
    let host = Host::release(changed, Some(sidecar), Route::Body(BINARY.to_vec())).await;
    let directory = tempfile::tempdir().unwrap();
    let error = host
        .installer(directory.path())
        .install()
        .await
        .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::CliInstall);
    assert!(
        error.to_string().contains("does not match its signature"),
        "{error}"
    );
    assert_eq!(host.binary_requests(), 0);
}

/// The CLI's updater refuses a release without a sidecar outside its
/// `allow-unsigned-legacy` policy; the installer always refuses it.
#[tokio::test]
async fn a_release_without_a_signature_is_refused() {
    let host = Host::release(manifest_for(BINARY), None, Route::Body(BINARY.to_vec())).await;
    let directory = tempfile::tempdir().unwrap();
    let error = host
        .installer(directory.path())
        .install()
        .await
        .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::CliInstall);
    assert!(error.to_string().contains("404"), "{error}");
    assert_eq!(host.binary_requests(), 0);
}

#[tokio::test]
async fn a_signature_made_with_another_key_is_refused_naming_both_keys() {
    let manifest = manifest_for(BINARY);
    let mut sidecar: serde_json::Value = serde_json::from_slice(&sidecar_for(&manifest)).unwrap();
    let other = "0".repeat(64);
    sidecar["publicKeySha256"] = json!(other);
    let host = Host::release(
        manifest,
        Some(serde_json::to_vec(&sidecar).unwrap()),
        Route::Body(BINARY.to_vec()),
    )
    .await;
    let directory = tempfile::tempdir().unwrap();
    let error = host
        .installer(directory.path())
        .install()
        .await
        .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::CliInstall);
    let message = error.to_string();
    assert!(message.contains(&other), "{message}");
    assert!(message.contains(&sha256(TEST_PUBLIC_KEY)), "{message}");
    assert_eq!(host.binary_requests(), 0);
}

#[tokio::test]
async fn an_unreadable_signature_is_refused() {
    let manifest = manifest_for(BINARY);
    let mut not_base64: serde_json::Value =
        serde_json::from_slice(&sidecar_for(&manifest)).unwrap();
    not_base64["signature"] = json!("not base64!");
    let mut not_canonical: serde_json::Value =
        serde_json::from_slice(&sidecar_for(&manifest)).unwrap();
    let signature = not_canonical["signature"]
        .as_str()
        .unwrap()
        .replace('=', "");
    not_canonical["signature"] = json!(signature);
    for sidecar in [
        b"<html>not json</html>".to_vec(),
        serde_json::to_vec(&not_base64).unwrap(),
        serde_json::to_vec(&not_canonical).unwrap(),
    ] {
        let host = Host::release(
            manifest.clone(),
            Some(sidecar),
            Route::Body(BINARY.to_vec()),
        )
        .await;
        let directory = tempfile::tempdir().unwrap();
        let error = host
            .installer(directory.path())
            .install()
            .await
            .unwrap_err();
        assert_eq!(error.kind(), ErrorKind::CliInstall, "{error}");
        assert_eq!(host.binary_requests(), 0);
    }
}

/// A signed manifest of another release is refused, as the CLI's updater
/// refuses it (`version_mismatch`), so an older signed manifest cannot be
/// served in place of the pinned one.
#[tokio::test]
async fn a_signed_manifest_of_another_version_is_refused() {
    let manifest = serde_json::to_vec(&json!({
        "version": "2.0.0",
        "platforms": {platform(): {"checksum": sha256(BINARY)}},
    }))
    .unwrap();
    let sidecar = sidecar_for(&manifest);
    let host = Host::release(manifest, Some(sidecar), Route::Body(BINARY.to_vec())).await;
    let directory = tempfile::tempdir().unwrap();
    let error = host
        .installer(directory.path())
        .install()
        .await
        .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::CliInstall);
    assert!(error.to_string().contains("2.0.0"), "{error}");
    assert_eq!(host.binary_requests(), 0);
}

/// Without the test key, the installer checks the key embedded in the
/// crate, so a manifest the test key signed is refused.
#[tokio::test]
async fn the_embedded_key_refuses_a_manifest_signed_with_another_key() {
    let host = Host::signed().await;
    let directory = tempfile::tempdir().unwrap();
    let error = CliInstaller::new()
        .download_base(&host.base)
        .install_dir(directory.path())
        .install()
        .await
        .unwrap_err();
    assert_eq!(error.kind(), ErrorKind::CliInstall);
    assert!(
        error.to_string().contains(&sha256(TEST_PUBLIC_KEY)),
        "{error}"
    );
    assert_eq!(host.binary_requests(), 0);
}
