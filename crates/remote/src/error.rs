//! Remote failures and how they look to the user.

use std::fmt;
use std::io;

use arke_core::net::{FailKind, LocationError};
use rust_i18n::t;

/// Why the server (or the transport to it) reported a failure, in the user's language
/// (`remote.reason.*` keys). Library and server texts are never shown as they are: callers log
/// them and pick the closest reason here, so no English detail leaks into the message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ServerReason {
    /// The server's reply could not be read (a malformed PROPFIND response).
    InvalidReply,
    /// The server's reply listed more items than Tetra reads.
    TooManyItems,
    /// The server has no room left (HTTP 507).
    InsufficientStorage,
    /// An HTTP status with no closer meaning.
    HttpStatus(u16),
    /// The server's reply was larger than Tetra reads.
    ReplyTooLarge,
    /// The HTTP transport failed; the WinHTTP error code.
    Transport(u32),
    /// The address could not be used as a URL.
    BadUrl(String),
    /// The file is over the 4 GB a WebDAV upload can carry.
    UploadTooLarge,
    /// SSH could not be started at all.
    SshUnavailable,
    /// The server listed an item under a name that can't be used.
    UnexpectedName(String),
    /// The item is a folder where a file was expected.
    NotAFile,
    /// The item is a file where a folder was expected.
    NotAFolder,
    /// HTTP is not available in this build or session.
    HttpUnavailable,
    /// The server presented a host certificate, which Tetra doesn't accept.
    HostCertificatesUnsupported,
    /// The SSH connection failed (the library's text is logged).
    SshFailed,
    /// The SFTP operation failed (the library's text is logged).
    SftpFailed,
    /// The server answered with an SFTP status code and no message.
    SftpStatus(u32),
    /// The server doesn't support the operation.
    UnsupportedOperation,
    /// The phone reported a failure; the Windows error code.
    DeviceFailed(i32),
    /// Connecting failed, with nothing closer known.
    Failed,
    /// An FTP reply code with no closer meaning (its text is logged).
    FtpStatus(u16),
    /// A name holds characters that can't be sent to the server.
    InvalidName,
    /// The server's name encoding can't take this name.
    NameEncoding,
    /// The FTP server wants an account name, which Tetra doesn't send.
    AccountRequired,
}

impl fmt::Display for ServerReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Self::InvalidReply => t!("remote.reason.invalid_reply"),
            Self::TooManyItems => t!("remote.reason.too_many_items"),
            Self::InsufficientStorage => t!("remote.reason.insufficient_storage"),
            Self::HttpStatus(code) => t!("remote.reason.http_status", code = code),
            Self::ReplyTooLarge => t!("remote.reason.reply_too_large"),
            Self::Transport(code) => t!("remote.reason.transport", code = code),
            Self::BadUrl(url) => t!("remote.reason.bad_url", url = url),
            Self::UploadTooLarge => t!("remote.reason.upload_too_large"),
            Self::SshUnavailable => t!("remote.reason.ssh_unavailable"),
            Self::UnexpectedName(name) => t!("remote.reason.unexpected_name", name = name),
            Self::NotAFile => t!("remote.reason.not_a_file"),
            Self::NotAFolder => t!("remote.reason.not_a_folder"),
            Self::HttpUnavailable => t!("remote.reason.http_unavailable"),
            Self::HostCertificatesUnsupported => {
                t!("remote.reason.host_certificates_unsupported")
            }
            Self::SshFailed => t!("remote.reason.ssh_failed"),
            Self::SftpFailed => t!("remote.reason.sftp_failed"),
            Self::SftpStatus(code) => t!("remote.reason.sftp_status", code = code),
            Self::UnsupportedOperation => t!("remote.reason.unsupported_operation"),
            Self::DeviceFailed(code) => {
                t!(
                    "remote.reason.device_failed",
                    code = format!("{code:#010x}")
                )
            }
            Self::Failed => t!("remote.reason.failed"),
            Self::FtpStatus(code) => t!("remote.reason.ftp_status", code = code),
            Self::InvalidName => t!("remote.reason.invalid_name"),
            Self::NameEncoding => t!("remote.reason.name_encoding"),
            Self::AccountRequired => t!("remote.reason.account_required"),
        };
        f.write_str(&text)
    }
}

/// Why a key file could not be used, in the user's language (`remote.key_reason.*` keys).
/// The library's own text is logged by the caller, never shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BadKeyReason {
    /// The file isn't a readable private key.
    Invalid,
    /// The RSA key in the file is not a valid key.
    RsaInvalid,
    /// Signing with the RSA key failed.
    RsaSigningFailed,
    /// The RSA key could not be used (the library's text is logged).
    RsaFailed,
}

impl fmt::Display for BadKeyReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Self::Invalid => t!("remote.key_reason.invalid"),
            Self::RsaInvalid => t!("remote.key_reason.rsa_invalid"),
            Self::RsaSigningFailed => t!("remote.key_reason.rsa_signing_failed"),
            Self::RsaFailed => t!("remote.key_reason.rsa_failed"),
        };
        f.write_str(&text)
    }
}

/// A server's host key as seen during connect.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostKey {
    /// `host` or `[host]:port`, as written in known_hosts.
    pub host: String,
    /// Key type, e.g. `ssh-ed25519`.
    pub algorithm: String,
    /// `SHA256:...`, as OpenSSH prints it.
    pub fingerprint: String,
    /// Base64 key data (the second field of a known_hosts line).
    pub key: String,
}

/// Why a remote operation failed.
#[derive(Debug, thiserror::Error)]
pub enum RemoteError {
    /// The host name does not resolve.
    #[error("{}", t!("remote.no_host", host = .0))]
    NoSuchHost(String),
    /// Connecting failed (refused, unreachable).
    #[error("{}", t!("remote.unreachable", host = .0))]
    Unreachable(String),
    /// No answer in time.
    #[error("{}", t!("remote.timeout"))]
    Timeout,
    /// The connection dropped mid-way.
    #[error("{}", t!("remote.lost"))]
    Lost,
    /// The server wants credentials and none are known.
    #[error("{}", t!("remote.needs_login"))]
    NeedsLogin,
    /// The server rejected the credentials.
    #[error("{}", t!("remote.login_failed"))]
    LoginFailed,
    /// No password was given and the SSH agent gave no key to try: none is running, or it holds
    /// none (#1628).
    #[error("{}", t!("remote.no_agent_key"))]
    NoAgentKey,
    /// No password was given and the server took none of the SSH agent's keys (#1628).
    #[error("{}", t!("remote.agent_refused"))]
    AgentRefused,
    /// First connection to this server: its key must be confirmed.
    #[error("{}", t!("remote.host_unknown", fingerprint = .0.fingerprint))]
    HostKeyUnknown(HostKey),
    /// The server's key is not the one seen before: possibly an attack.
    #[error("{}", t!("remote.host_changed", host = .0.host))]
    HostKeyChanged(HostKey),
    /// The server proves its key with SHA-1 only (`ssh-rsa`), which can be forged; the user hasn't
    /// allowed that for the location (#2465).
    #[error("{}", t!("remote.old_host_key"))]
    OldHostKey,
    /// Credentials would go out unencrypted (Basic auth over plain HTTP, FTP).
    #[error("{}", t!("remote.insecure"))]
    Insecure,
    /// The HTTPS certificate is not trusted by Windows.
    #[error("{}", t!("remote.cert"))]
    Certificate,
    /// The server sent the request on to another server (`https://host:port`, see
    /// [`crate::redirect::server_of`]), which the user hasn't allowed for the location: they are
    /// asked first, and the sign-in never goes along (#381).
    #[error("{}", t!("remote.elsewhere", host = crate::redirect::shown_server(.0)))]
    Elsewhere(String),
    /// The key file could not be read or is not a supported private key.
    #[error("{}", t!("remote.bad_key", reason = .0))]
    BadKey(BadKeyReason),
    /// No such file or folder.
    #[error("{}", t!("remote.not_found"))]
    NotFound,
    /// No permission.
    #[error("{}", t!("remote.denied"))]
    Denied,
    /// An item with that name already exists.
    #[error("{}", t!("remote.exists"))]
    Exists,
    /// Too large for a preview.
    #[error("{}", t!("remote.too_large"))]
    TooLarge,
    /// The user cancelled.
    #[error("{}", t!("remote.cancelled"))]
    Cancelled,
    /// The device doesn't let this be changed: its storage is read-only, or it has no command for
    /// it (`mtp.rs`).
    #[error("{}", t!("remote.read_only"))]
    ReadOnly,
    /// The device can't do this itself (a move or copy between its folders); the caller goes
    /// another way.
    #[error("{}", t!("remote.unsupported"))]
    Unsupported,
    /// Not enough free space on the device.
    #[error("{}", t!("remote.no_space"))]
    NoSpace,
    /// A copy didn't come out whole (its size isn't the original's), and was removed.
    #[error("{}", t!("remote.incomplete"))]
    Incomplete,
    /// Part of a file stayed on the device and couldn't be removed (it went away, or refused).
    #[error("{}", t!("remote.left_behind", name = .0))]
    LeftBehind(String),
    /// The phone refused access: its screen is locked, or it isn't sharing files.
    #[error("{}", t!("remote.locked"))]
    Locked,
    /// The device was disconnected.
    #[error("{}", t!("remote.device_gone"))]
    DeviceGone,
    /// The device is there but doesn't answer. It often takes plugging it in again: a phone whose
    /// transfer was cut off answers no program until then.
    #[error("{}", t!("remote.device_silent"))]
    DeviceSilent,
    /// The server answered with an error of its own.
    #[error("{}", t!("remote.server", reason = .0))]
    Server(ServerReason),
    /// Reading or writing the local side failed.
    #[error("{0}")]
    Local(#[from] io::Error),
}

/// Result of a remote operation.
pub type RemoteResult<T> = Result<T, RemoteError>;

impl RemoteError {
    /// The button the UI offers for this failure.
    pub const fn fail_kind(&self) -> FailKind {
        match self {
            Self::NoSuchHost(_) | Self::Unreachable(_) | Self::Timeout | Self::Lost => {
                FailKind::Offline
            }
            Self::NeedsLogin
            | Self::NoAgentKey
            | Self::AgentRefused
            | Self::LoginFailed
            | Self::HostKeyUnknown(_)
            | Self::HostKeyChanged(_)
            // The sign-in dialog is where the user can allow plain http or an old signature for
            // the location, and being sent on to another server.
            | Self::Insecure
            | Self::OldHostKey
            | Self::Elsewhere(_)
            | Self::BadKey(_) => FailKind::NeedsLogin,
            _ => FailKind::Other,
        }
    }

    /// Whether the connection is likely dead (worth reconnecting once).
    pub(crate) const fn is_connection(&self) -> bool {
        matches!(self, Self::Lost | Self::Timeout)
    }

    /// As an `io::Error` for the `Fs` boundary; the message and button survive the trip
    /// (see [`LocationError`]).
    pub fn into_io(self) -> io::Error {
        let kind = match &self {
            Self::NotFound | Self::DeviceGone => io::ErrorKind::NotFound,
            Self::Denied
            | Self::NeedsLogin
            | Self::NoAgentKey
            | Self::AgentRefused
            | Self::LoginFailed
            | Self::Locked => io::ErrorKind::PermissionDenied,
            Self::ReadOnly => io::ErrorKind::ReadOnlyFilesystem,
            Self::Unsupported => io::ErrorKind::Unsupported,
            Self::NoSpace => io::ErrorKind::StorageFull,
            Self::Exists => io::ErrorKind::AlreadyExists,
            Self::Timeout | Self::DeviceSilent => io::ErrorKind::TimedOut,
            Self::Cancelled => io::ErrorKind::Interrupted,
            Self::Local(err) => err.kind(),
            _ => io::ErrorKind::Other,
        };
        LocationError {
            message: self.to_string(),
            kind: self.fail_kind(),
        }
        .into_io(kind)
    }
}

impl From<RemoteError> for io::Error {
    fn from(err: RemoteError) -> Self {
        err.into_io()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn errors_keep_their_message_and_button_through_io() {
        let io = RemoteError::NotFound.into_io();
        assert_eq!(io.kind(), io::ErrorKind::NotFound);
        let (message, kind) = arke_core::net::describe(&io, true);
        assert_eq!(message, RemoteError::NotFound.to_string());
        assert_eq!(kind, FailKind::Other);
        let (_, kind) = arke_core::net::describe(&RemoteError::Timeout.into_io(), true);
        assert_eq!(kind, FailKind::Offline);
        let (_, kind) = arke_core::net::describe(&RemoteError::NeedsLogin.into_io(), true);
        assert_eq!(kind, FailKind::NeedsLogin);
    }
}
