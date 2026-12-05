//! Installing the CLI release the crate is tested against (feature
//! `install-cli`).
//!
//! The Python wheel bundles the CLI of its release and runs it before any
//! other (`subprocess_cli.py:272-277`, `:330-343`), and writes the version
//! beside it in `claude.version` (`scripts/download_cli.py:352-370`). A
//! crate cannot carry a binary of about 400 MB, so [`install_cli`] fetches
//! [`CLI_VERSION`] into `<reserved>/<CLI_VERSION>/`, the directory
//! [`find_cli`](super::find_cli) searches first.
//!
//! The download follows the protocol of the CLI's own updater and of
//! `.github/scripts/install-cli.sh`: `<base>/<version>/manifest.json`, its
//! signature in `<base>/<version>/manifest.json.raw-sig.json`, and the
//! binary in `<base>/<version>/<platform>/claude` (`claude.exe` on
//! `win32-*`). The manifest's signature is checked before the binary is
//! requested, as the CLI 2.1.335 updater checks it: the sidecar names the
//! SHA-256 of the signing key's `SubjectPublicKeyInfo`, which must be the
//! key embedded here, copied from that CLI, and the RSASSA-PKCS1-v1_5
//! signature with SHA-512 covers `claude-code-manifest-v1\0` followed by
//! the manifest bytes. The binary must then match the SHA-256 the manifest
//! gives for the platform.
//!
//! HTTPS goes through `reqwest` and `rustls` on the `ring` provider, given
//! to the client directly, so the program's own process-wide `rustls`
//! provider is left alone. Certificates are checked against the system's
//! root certificates (`rustls-platform-verifier`), so a certificate
//! authority a company installs on its machines is trusted.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use serde::Deserialize;
use tokio::io::AsyncWriteExt;

use crate::CLI_VERSION;
use crate::error::{Error, Result};

const DEFAULT_DOWNLOAD_BASE: &str = "https://downloads.claude.ai/claude-code-releases";
const VERSION_FILE: &str = "claude.version";
const MANIFEST_FILE: &str = "manifest.json";
const SIDECAR_FILE: &str = "manifest.json.raw-sig.json";
/// The context prefix the release signature covers before the manifest
/// bytes (CLI 2.1.335: `Buffer.from("claude-code-manifest-v1\x00")`).
const MANIFEST_CONTEXT: &[u8] = b"claude-code-manifest-v1\0";
const SIDECAR_SCHEMA: u64 = 1;
const SIDECAR_ALGORITHM: &str = "RSASSA-PKCS1-v1_5-SHA512";
/// The most a manifest or its sidecar may weigh: both are a few KiB, so a
/// host that sends more is refused before it fills memory.
const MAX_METADATA_BYTES: usize = 1 << 20;
/// The most a binary may weigh when its manifest gives no `size`: the CLI
/// 2.1.335 binary is about 420 MB on Linux x86-64.
const MAX_BINARY_BYTES: u64 = 2 << 30;
const CONNECT_TIMEOUT: Duration = Duration::from_secs(30);
/// A download that receives nothing for this long fails, as the CLI's
/// updater gives up on a stalled download after 120 seconds.
const READ_TIMEOUT: Duration = Duration::from_secs(120);
/// The key the CLI 2.1.335 updater checks release manifests with, as the
/// DER `SubjectPublicKeyInfo` of its PEM text: a 4096-bit RSA key whose
/// SHA-256 is the `publicKeySha256` of the release sidecars.
const RELEASE_KEY: &[u8] = include_bytes!("claude-code-release-key.der");

/// Installs the Claude Code CLI release the crate is tested against,
/// [`CLI_VERSION`], in the install directory the crate reserves, where
/// [`find_cli`](super::find_cli) looks first, and returns the path of the
/// binary.
///
/// Runs [`CliInstaller::new`] with its defaults: the release host of
/// Anthropic, and `<reserved>/<CLI_VERSION>/` (for example
/// `~/.local/share/claude-agent-rust-sdk/cli/2.1.335/claude` on Linux). The
/// release manifest's signature is checked before the binary is
/// downloaded, and the binary against the digest the manifest gives. An
/// install already in place that matches is kept without a download.
///
/// # Errors
///
/// See [`CliInstaller::install`].
pub async fn install_cli() -> Result<PathBuf> {
    CliInstaller::new().install().await
}

/// Installs the CLI release the crate is tested against, [`CLI_VERSION`],
/// from a download host into an install directory.
///
/// The binary always is [`CLI_VERSION`], the release the crate is tested
/// against; a program that wants another release sets `cli_path`. It goes
/// in `<install_dir>/<CLI_VERSION>/`, so programs built on different crate
/// versions keep their own CLI, with `claude.version` beside it.
///
/// The download trusts the system's root certificates, and the release
/// manifest's signature is checked against the key of the CLI's own
/// updater before the binary is downloaded; the binary must match the
/// SHA-256 the manifest gives for this platform. Nothing partial is left in
/// place: the binary is written to a temporary file beside its target and
/// moved there only once it matches.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct CliInstaller {
    download_base: String,
    install_dir: Option<PathBuf>,
    public_key: Vec<u8>,
}

impl Default for CliInstaller {
    fn default() -> Self {
        Self::new()
    }
}

impl CliInstaller {
    /// An installer with the release host of Anthropic,
    /// `https://downloads.claude.ai/claude-code-releases`, and the install
    /// directory the crate reserves.
    #[must_use]
    pub fn new() -> Self {
        Self {
            download_base: DEFAULT_DOWNLOAD_BASE.to_owned(),
            install_dir: None,
            public_key: RELEASE_KEY.to_vec(),
        }
    }

    /// Sets the URL the releases are downloaded from, a mirror of the
    /// release host. It must use `https://`; `http://` is accepted only on
    /// a loopback address.
    #[must_use]
    pub fn download_base(mut self, base: impl Into<String>) -> Self {
        self.download_base = base.into();
        self
    }

    /// Sets the directory the release goes under, in
    /// `<install_dir>/<CLI_VERSION>/`, instead of the reserved one.
    /// [`find_cli`](super::find_cli) searches only the reserved directory.
    #[must_use]
    pub fn install_dir(mut self, directory: impl Into<PathBuf>) -> Self {
        self.install_dir = Some(directory.into());
        self
    }

    /// Replaces the key the release manifest must be signed with, given as
    /// a DER `SubjectPublicKeyInfo`. Only for tests, which sign their own
    /// manifests: it exists with the `testing` feature alone, so a program
    /// built without it always checks Anthropic's key.
    #[cfg(feature = "testing")]
    #[must_use]
    pub fn manifest_public_key(mut self, spki_der: impl Into<Vec<u8>>) -> Self {
        self.public_key = spki_der.into();
        self
    }

    /// Installs [`CLI_VERSION`] and returns the path of the binary.
    ///
    /// # Errors
    ///
    /// Returns [`ErrorKind::Config`](crate::ErrorKind::Config) when the
    /// download base is not an `https://` URL (or an `http://` one on
    /// loopback) or no install directory can be determined, before any
    /// request; [`ErrorKind::CliInstall`](crate::ErrorKind::CliInstall)
    /// when this platform has no release, a download fails, the manifest's
    /// signature is missing, unreadable, made with another key or does not
    /// match, the manifest names another version or no binary for this
    /// platform, or the binary does not match its digest; and
    /// [`ErrorKind::Io`](crate::ErrorKind::Io) when the files cannot be
    /// written.
    pub async fn install(&self) -> Result<PathBuf> {
        let base = download_base(&self.download_base)?;
        let root = match &self.install_dir {
            Some(directory) => directory.clone(),
            None => super::managed_install_dir().ok_or_else(|| {
                Error::config(
                    "Cannot determine the install directory reserved for the Claude Code CLI; \
                     set one with CliInstaller::install_dir",
                )
            })?,
        };
        let platform = current_platform().ok_or_else(|| {
            Error::cli_install(format!(
                "Claude Code has no release for this platform ({}-{})",
                std::env::consts::OS,
                std::env::consts::ARCH
            ))
        })?;
        let client = http_client(base.scheme() == "https")?;
        let release = format!("{}/{CLI_VERSION}", base.as_str().trim_end_matches('/'));

        let manifest_url = format!("{release}/{MANIFEST_FILE}");
        let manifest = fetch(&client, &manifest_url)
            .await
            .map_err(|error| error.into_error(&manifest_url))?;
        let sidecar = match fetch(&client, &format!("{release}/{SIDECAR_FILE}")).await {
            Ok(sidecar) => sidecar,
            Err(Fetched::Status(status)) if status == reqwest::StatusCode::NOT_FOUND => {
                return Err(Error::cli_install(format!(
                    "No signature is published for the release manifest of Claude Code \
                     {CLI_VERSION} ({release}/{SIDECAR_FILE} answered {status}); an unsigned \
                     manifest is refused"
                )));
            }
            Err(error) => return Err(error.into_error(&format!("{release}/{SIDECAR_FILE}"))),
        };
        let manifest = verify_manifest(&manifest, &sidecar, &self.public_key)?;
        let checksum = manifest.checksum(&platform)?;
        let size = manifest.size(&platform);

        let name = binary_name(&platform);
        let directory = root.join(CLI_VERSION);
        let binary = directory.join(name);
        if installed(&directory, &binary, &checksum).await {
            return Ok(binary);
        }
        let created = directory.clone();
        crate::blocking::run(move || std::fs::create_dir_all(&created))
            .await?
            .map_err(|error| Error::io("Cannot create the Claude Code install directory", error))?;
        let url = format!("{release}/{platform}/{name}");
        let expected = Expected {
            checksum: &checksum,
            size,
            platform: &platform,
        };
        download(&client, &url, &directory, &binary, &expected).await?;
        write_version_file(&directory).await?;
        Ok(binary)
    }
}

/// The download base as a URL: `https://`, or `http://` on loopback.
///
/// A base that holds a user name or a password is refused, and the base is
/// quoted in an error only once both are gone, so a credential never
/// reaches a log through an error message.
fn download_base(base: &str) -> Result<reqwest::Url> {
    const RULE: &str = "The Claude Code download base must be an https:// URL (http:// only on a \
                        loopback address)";
    let Ok(url) = reqwest::Url::parse(base) else {
        return Err(Error::config(format!("{RULE}; the one given is not a URL")));
    };
    if !url.username().is_empty() || url.password().is_some() {
        return Err(Error::config(
            "The Claude Code download base must not hold a user name or a password",
        ));
    }
    let refused = || Error::config(format!("{RULE}, not {url}"));
    let loopback = url.host_str().is_some_and(|host| {
        host.eq_ignore_ascii_case("localhost")
            || host
                .trim_start_matches('[')
                .trim_end_matches(']')
                .parse::<std::net::IpAddr>()
                .is_ok_and(|address| address.is_loopback())
    });
    match url.scheme() {
        "https" => Ok(url),
        "http" if loopback => Ok(url),
        _ => Err(refused()),
    }
}

/// The HTTP client of one install: `rustls` on the `ring` provider, with
/// the platform's verifier, and only HTTPS unless the base is a loopback
/// `http://` URL.
///
/// `rustls` 0.23.48 deprecates its `ring` provider because `ring` has no
/// post-quantum key exchange. That exchange protects the secrecy of a
/// connection against later decryption; the files fetched here are public,
/// and their integrity rests on the release signature and the digest, not
/// on the connection. `ring` is kept so that one crypto library serves the
/// connection, the digest and the signature check.
#[expect(
    deprecated,
    reason = "the ring provider lacks only post-quantum key exchange, which public files do not need"
)]
fn http_client(https_only: bool) -> Result<reqwest::Client> {
    use rustls_platform_verifier::BuilderVerifierExt;

    let failed = |error: &dyn std::fmt::Display| {
        Error::cli_install(format!("Cannot set up the HTTPS client: {error}"))
    };
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let tls = rustls::ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|error| failed(&error))?
        .with_platform_verifier()
        .map_err(|error| failed(&error))?
        .with_no_client_auth();
    reqwest::Client::builder()
        .tls_backend_preconfigured(tls)
        .https_only(https_only)
        .connect_timeout(CONNECT_TIMEOUT)
        .read_timeout(READ_TIMEOUT)
        .build()
        .map_err(|error| failed(&error))
}

/// Why a fetch failed.
enum Fetched {
    Status(reqwest::StatusCode),
    Transport(reqwest::Error),
    TooLarge(u64),
}

impl Fetched {
    fn into_error(self, url: &str) -> Error {
        match self {
            Self::Status(status) => {
                Error::cli_install(format!("The download of {url} failed: {status}"))
            }
            Self::Transport(error) => Error::cli_install(format!("The download of {url} failed"))
                .with_source(error.without_url()),
            Self::TooLarge(limit) => Error::cli_install(format!(
                "The download of {url} failed: the host sent more than the {limit} bytes expected"
            )),
        }
    }
}

async fn fetch_response(
    client: &reqwest::Client,
    url: &str,
) -> std::result::Result<reqwest::Response, Fetched> {
    let response = client.get(url).send().await.map_err(Fetched::Transport)?;
    if response.status().is_success() {
        Ok(response)
    } else {
        Err(Fetched::Status(response.status()))
    }
}

/// The body of a manifest or a sidecar, read up to [`MAX_METADATA_BYTES`].
async fn fetch(client: &reqwest::Client, url: &str) -> std::result::Result<Vec<u8>, Fetched> {
    let mut response = fetch_response(client, url).await?;
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(Fetched::Transport)? {
        if body.len() + chunk.len() > MAX_METADATA_BYTES {
            return Err(Fetched::TooLarge(MAX_METADATA_BYTES as u64));
        }
        body.extend_from_slice(&chunk);
    }
    Ok(body)
}

/// The sidecar of a release manifest, as the CLI's updater reads it.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Sidecar {
    schema: u64,
    algorithm: String,
    signature: String,
    public_key_sha256: String,
}

/// The parts of a release manifest the installer reads.
#[derive(Debug, Deserialize)]
struct Manifest {
    version: String,
    platforms: serde_json::Map<String, serde_json::Value>,
}

impl Manifest {
    /// The SHA-256 of the binary of `platform`, in lowercase hex.
    fn checksum(&self, platform: &str) -> Result<String> {
        let checksum = self
            .platforms
            .get(platform)
            .and_then(|entry| entry.get("checksum"))
            .and_then(serde_json::Value::as_str)
            .ok_or_else(|| {
                Error::cli_install(format!(
                    "The release manifest of Claude Code {CLI_VERSION} has no binary for {platform}"
                ))
            })?;
        if checksum.len() != 64 || !checksum.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err(Error::cli_install(format!(
                "The release manifest of Claude Code {CLI_VERSION} gives no SHA-256 for {platform}: \
                 {checksum}"
            )));
        }
        Ok(checksum.to_ascii_lowercase())
    }

    /// The size in bytes the manifest gives for the binary of `platform`,
    /// when it gives one.
    fn size(&self, platform: &str) -> Option<u64> {
        self.platforms
            .get(platform)
            .and_then(|entry| entry.get("size"))
            .and_then(serde_json::Value::as_u64)
    }
}

/// Checks the manifest against its sidecar as the CLI 2.1.335 updater
/// does, in its order: the sidecar's shape and its canonical base64, the
/// key named by `publicKeySha256`, the signature, then the version the
/// manifest names.
fn verify_manifest(manifest: &[u8], sidecar: &[u8], public_key: &[u8]) -> Result<Manifest> {
    use base64::Engine;
    use base64::engine::general_purpose::STANDARD;

    let malformed = |why: &str| {
        Error::cli_install(format!(
            "The signature of the release manifest of Claude Code {CLI_VERSION} is unreadable: \
             {why}"
        ))
    };
    let sidecar: Sidecar = serde_json::from_slice(sidecar)
        .map_err(|error| malformed(&format!("not a signature record ({error})")))?;
    if sidecar.schema != SIDECAR_SCHEMA || sidecar.algorithm != SIDECAR_ALGORITHM {
        return Err(malformed(&format!(
            "schema {} with {}, where {SIDECAR_SCHEMA} with {SIDECAR_ALGORITHM} is expected",
            sidecar.schema, sidecar.algorithm
        )));
    }
    if sidecar.public_key_sha256.len() != 64
        || !sidecar
            .public_key_sha256
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
    {
        return Err(malformed("publicKeySha256 is not a lowercase SHA-256"));
    }
    let signature = STANDARD
        .decode(&sidecar.signature)
        .ok()
        .filter(|signature| {
            !signature.is_empty() && STANDARD.encode(signature) == sidecar.signature
        })
        .ok_or_else(|| malformed("the signature is not canonical base64"))?;

    let trusted = hex(ring::digest::digest(&ring::digest::SHA256, public_key).as_ref());
    if sidecar.public_key_sha256 != trusted {
        return Err(Error::cli_install(format!(
            "The release manifest of Claude Code {CLI_VERSION} is signed with the key whose \
             SHA-256 is {}, not the key the crate trusts, whose SHA-256 is {trusted}",
            sidecar.public_key_sha256
        )));
    }
    let key = rsa_public_key(public_key).ok_or_else(|| {
        Error::cli_install("The key the crate trusts is not an RSA SubjectPublicKeyInfo")
    })?;
    let signed = [MANIFEST_CONTEXT, manifest].concat();
    ring::signature::UnparsedPublicKey::new(&ring::signature::RSA_PKCS1_2048_8192_SHA512, key)
        .verify(&signed, &signature)
        .map_err(|_| {
            Error::cli_install(format!(
                "The release manifest of Claude Code {CLI_VERSION} does not match its signature"
            ))
        })?;

    let parsed: Manifest = serde_json::from_slice(manifest).map_err(|error| {
        Error::cli_install(format!(
            "The release manifest of Claude Code {CLI_VERSION} is not readable: {error}"
        ))
    })?;
    if parsed.version != CLI_VERSION {
        return Err(Error::cli_install(format!(
            "The release manifest names Claude Code {}, not {CLI_VERSION}",
            parsed.version
        )));
    }
    Ok(parsed)
}

/// The `RSAPublicKey` inside a DER `SubjectPublicKeyInfo`, the form `ring`
/// verifies with: the content of its `BIT STRING`, after the byte that
/// counts its unused bits.
fn rsa_public_key(spki: &[u8]) -> Option<&[u8]> {
    const SEQUENCE: u8 = 0x30;
    const BIT_STRING: u8 = 0x03;

    let (SEQUENCE, body, []) = der_element(spki)? else {
        return None;
    };
    let (SEQUENCE, _algorithm, rest) = der_element(body)? else {
        return None;
    };
    let (BIT_STRING, bits, []) = der_element(rest)? else {
        return None;
    };
    match bits.split_first()? {
        (0, key) => Some(key),
        _ => None,
    }
}

/// One DER element: its tag, its content, and what follows it.
fn der_element(input: &[u8]) -> Option<(u8, &[u8], &[u8])> {
    let (&tag, rest) = input.split_first()?;
    let (&first, rest) = rest.split_first()?;
    let (length, rest) = if first < 0x80 {
        (usize::from(first), rest)
    } else {
        let count = usize::from(first & 0x7f);
        if count == 0 || count > 4 {
            return None;
        }
        let (bytes, rest) = rest.split_at_checked(count)?;
        let length = bytes
            .iter()
            .fold(0_usize, |length, byte| (length << 8) | usize::from(*byte));
        (length, rest)
    };
    let (content, rest) = rest.split_at_checked(length)?;
    Some((tag, content, rest))
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;

    bytes.iter().fold(String::new(), |mut text, byte| {
        let _ = write!(text, "{byte:02x}");
        text
    })
}

/// The release platform of this build: the CLI names its releases by
/// system, architecture and, on Linux, C library.
fn current_platform() -> Option<String> {
    let libc = if cfg!(target_env = "musl") {
        "musl"
    } else {
        "gnu"
    };
    platform_name(std::env::consts::OS, std::env::consts::ARCH, libc)
}

/// The release platform for a system, an architecture and a C library, as
/// Rust names them (`std::env::consts::OS`, `ARCH`, and `target_env`).
///
/// The C library is the one this binary was built for: a binary built for
/// a `gnu` target links glibc, so its host has glibc, and one built for
/// `musl` runs on any Linux. The TypeScript SDK detects it at run time only
/// because Node is one binary on every Linux.
fn platform_name(os: &str, arch: &str, libc: &str) -> Option<String> {
    let os = match os {
        "linux" => "linux",
        "macos" => "darwin",
        "windows" => "win32",
        _ => return None,
    };
    let arch = match arch {
        "x86_64" => "x64",
        "aarch64" => "arm64",
        _ => return None,
    };
    let musl = if os == "linux" && libc == "musl" {
        "-musl"
    } else {
        ""
    };
    Some(format!("{os}-{arch}{musl}"))
}

/// The file name of the binary of a platform, as the CLI names it:
/// `claude.exe` on `win32-*`, `claude` elsewhere.
fn binary_name(platform: &str) -> &'static str {
    if platform.starts_with("win32") {
        "claude.exe"
    } else {
        "claude"
    }
}

/// Whether the release is already in place: `claude.version` names
/// [`CLI_VERSION`] and the binary matches `checksum`.
async fn installed(directory: &Path, binary: &Path, checksum: &str) -> bool {
    let version = directory.join(VERSION_FILE);
    let binary = binary.to_path_buf();
    let checksum = checksum.to_owned();
    crate::blocking::run(move || {
        std::fs::read_to_string(version).is_ok_and(|text| text.trim() == CLI_VERSION)
            && file_sha256(&binary).is_ok_and(|digest| digest == checksum)
    })
    .await
    .unwrap_or(false)
}

fn file_sha256(path: &Path) -> std::io::Result<String> {
    use std::io::Read;

    let mut file = std::fs::File::open(path)?;
    let mut context = ring::digest::Context::new(&ring::digest::SHA256);
    let mut buffer = vec![0_u8; 1 << 20];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            return Ok(hex(context.finish().as_ref()));
        }
        context.update(buffer.get(..read).unwrap_or_default());
    }
}

/// What the verified manifest says of the binary of this platform.
#[derive(Clone, Copy)]
struct Expected<'a> {
    checksum: &'a str,
    size: Option<u64>,
    platform: &'a str,
}

/// Downloads the binary into a temporary file of `directory`, checks its
/// digest, makes it executable, and moves it to `binary`. A body longer
/// than the manifest's `size` (or [`MAX_BINARY_BYTES`] when it gives none)
/// is refused as it arrives, so a host cannot fill the disk before the
/// digest is checked. A failure at any step drops the temporary file,
/// which removes it.
async fn download(
    client: &reqwest::Client,
    url: &str,
    directory: &Path,
    binary: &Path,
    expected: &Expected<'_>,
) -> Result<()> {
    let Expected {
        checksum,
        size,
        platform,
    } = *expected;
    let limit = size.unwrap_or(MAX_BINARY_BYTES);
    let io = |error| Error::io("Cannot write the Claude Code binary", error);
    let temporary = {
        let directory = directory.to_path_buf();
        crate::blocking::run(move || {
            tempfile::Builder::new()
                .prefix(".claude-download-")
                .tempfile_in(directory)
        })
        .await?
        .map_err(io)?
    };
    let mut file = tokio::fs::File::from_std(temporary.as_file().try_clone().map_err(io)?);
    let mut response = fetch_response(client, url)
        .await
        .map_err(|error| error.into_error(url))?;
    let mut context = ring::digest::Context::new(&ring::digest::SHA256);
    let mut received: u64 = 0;
    loop {
        let chunk = response
            .chunk()
            .await
            .map_err(|error| Fetched::Transport(error).into_error(url))?;
        let Some(chunk) = chunk else {
            break;
        };
        received = received.saturating_add(chunk.len() as u64);
        if received > limit {
            return Err(Fetched::TooLarge(limit).into_error(url));
        }
        context.update(&chunk);
        file.write_all(&chunk).await.map_err(io)?;
    }
    file.flush().await.map_err(io)?;
    file.sync_all().await.map_err(io)?;
    drop(file);

    let actual = hex(context.finish().as_ref());
    if actual != checksum {
        return Err(Error::cli_install(format!(
            "The Claude Code {CLI_VERSION} binary for {platform} does not match the release \
             manifest: expected SHA-256 {checksum}, got {actual}"
        )));
    }
    let binary = binary.to_path_buf();
    let checksum = checksum.to_owned();
    crate::blocking::run(move || {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            temporary
                .as_file()
                .set_permissions(std::fs::Permissions::from_mode(0o755))?;
        }
        match temporary.persist(&binary) {
            Ok(_) => Ok(()),
            Err(error) if file_sha256(&binary).is_ok_and(|digest| digest == checksum) => {
                drop(error);
                Ok(())
            }
            Err(error) => Err(error.error),
        }
    })
    .await?
    .map_err(io)
}

/// Writes `claude.version` beside the binary, as the Python SDK's bundling
/// step writes it (`scripts/download_cli.py`), through a temporary file
/// so a reader never sees it half written.
///
/// On Windows, replacing a file that another install is replacing at the
/// same moment fails with "Access is denied"; the move then counts as done
/// when the file in place already names [`CLI_VERSION`], as the binary's
/// move counts as done when the binary in place matches its digest.
async fn write_version_file(directory: &Path) -> Result<()> {
    let directory = directory.to_path_buf();
    crate::blocking::run(move || {
        use std::io::Write;

        let mut temporary = tempfile::Builder::new()
            .prefix(".claude-version-")
            .tempfile_in(&directory)?;
        temporary.write_all(format!("{CLI_VERSION}\n").as_bytes())?;
        let target = directory.join(VERSION_FILE);
        match temporary.persist(&target) {
            Ok(_) => Ok(()),
            Err(error)
                if std::fs::read_to_string(&target)
                    .is_ok_and(|text| text.trim() == CLI_VERSION) =>
            {
                drop(error);
                Ok(())
            }
            Err(error) => Err(error.error),
        }
    })
    .await?
    .map_err(|error| Error::io("Cannot write the Claude Code version file", error))
}

#[cfg(test)]
mod tests {
    use super::{RELEASE_KEY, hex, platform_name, rsa_public_key, verify_manifest};

    #[test]
    fn the_release_platform_follows_the_system_the_architecture_and_the_c_library() {
        let cases = [
            ("linux", "x86_64", "musl", Some("linux-x64-musl")),
            ("linux", "aarch64", "musl", Some("linux-arm64-musl")),
            ("linux", "x86_64", "gnu", Some("linux-x64")),
            ("linux", "aarch64", "gnu", Some("linux-arm64")),
            ("macos", "aarch64", "", Some("darwin-arm64")),
            ("macos", "x86_64", "", Some("darwin-x64")),
            ("windows", "x86_64", "msvc", Some("win32-x64")),
            ("windows", "aarch64", "msvc", Some("win32-arm64")),
            ("windows", "x86_64", "musl", Some("win32-x64")),
            ("freebsd", "x86_64", "", None),
            ("linux", "riscv64", "gnu", None),
        ];
        for (os, arch, libc, expected) in cases {
            assert_eq!(
                platform_name(os, arch, libc).as_deref(),
                expected,
                "{os} {arch} {libc}"
            );
        }
    }

    /// The key embedded in the crate is the one the release sidecars of
    /// `CLI_VERSION` name: the fixture records the `publicKeySha256` of
    /// the real sidecar of 2.1.335, read once from the release host.
    #[test]
    fn the_embedded_key_is_the_one_the_release_sidecar_names() {
        let sidecar: serde_json::Value = serde_json::from_str(include_str!(
            "fixtures/release-2.1.335-manifest.json.raw-sig.json"
        ))
        .unwrap();
        let named = sidecar["publicKeySha256"].as_str().unwrap();
        assert_eq!(
            hex(ring::digest::digest(&ring::digest::SHA256, RELEASE_KEY).as_ref()),
            named
        );
        assert!(rsa_public_key(RELEASE_KEY).is_some());
    }

    /// The real manifest of 2.1.335 and its real sidecar pass the check
    /// with the embedded key, and fail it once one byte changes.
    #[test]
    fn the_real_release_manifest_passes_the_check_and_a_changed_byte_fails_it() {
        let manifest = include_bytes!("fixtures/release-2.1.335-manifest.json");
        let sidecar = include_bytes!("fixtures/release-2.1.335-manifest.json.raw-sig.json");
        let checked = verify_manifest(manifest, sidecar, RELEASE_KEY);
        if crate::CLI_VERSION == "2.1.335" {
            let checked = checked.unwrap();
            assert_eq!(checked.version, "2.1.335");
            assert!(checked.checksum("linux-x64").is_ok());
        }
        let mut changed = manifest.to_vec();
        if let Some(byte) = changed.iter_mut().find(|byte| **byte == b'1') {
            *byte = b'2';
        }
        let error = verify_manifest(&changed, sidecar, RELEASE_KEY).unwrap_err();
        assert_eq!(error.kind(), crate::ErrorKind::CliInstall);
    }
}
