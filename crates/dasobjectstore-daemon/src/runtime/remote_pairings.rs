use crate::api::{
    RemoteEasyconnectApprovalContext, RemoteEasyconnectPairingState,
    RemoteEasyconnectPairingStatusResponse, RemoteEasyconnectSessionCredentials,
};
use serde::{Deserialize, Serialize};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};
#[cfg(unix)]
use std::{os::unix::fs::OpenOptionsExt, os::unix::fs::PermissionsExt};

pub const REMOTE_EASYCONNECT_PAIRING_DIR_NAME: &str = "remote-easyconnect";
pub const REMOTE_EASYCONNECT_PAIRING_FILE_NAME: &str = "pairings.json";
pub const REMOTE_EASYCONNECT_PAIRING_SCHEMA: u16 = 1;
pub const REMOTE_EASYCONNECT_PAIRING_TTL_SECONDS: u64 = 5 * 60;
pub const REMOTE_EASYCONNECT_APPROVAL_TTL_SECONDS: u64 = 2 * 60;
/// Maximum number of pending or approved pairing capabilities retained at once.
pub const REMOTE_EASYCONNECT_MAX_LIVE_PAIRINGS: usize = 1_024;

pub fn remote_easyconnect_pairing_store_path(state_dir: impl AsRef<Path>) -> PathBuf {
    state_dir
        .as_ref()
        .join(REMOTE_EASYCONNECT_PAIRING_DIR_NAME)
        .join(REMOTE_EASYCONNECT_PAIRING_FILE_NAME)
}

pub trait RemoteEasyconnectPairingStore: Send + Sync {
    fn create(
        &self,
        pairing: RemoteEasyconnectPairingRecord,
    ) -> Result<(), RemoteEasyconnectPairingStoreError>;

    fn approve(
        &self,
        approval: RemoteEasyconnectPairingApproval,
        approved_at_utc: &str,
    ) -> Result<RemoteEasyconnectPairingRecord, RemoteEasyconnectPairingStoreError>;

    fn status(
        &self,
        pairing_id: &str,
        now_utc: &str,
    ) -> Result<RemoteEasyconnectPairingStatusResponse, RemoteEasyconnectPairingStoreError>;

    fn status_by_browser_handoff(
        &self,
        browser_handoff_reference: &str,
        now_utc: &str,
    ) -> Result<RemoteEasyconnectPairingStatusResponse, RemoteEasyconnectPairingStoreError>;

    fn prepare_exchange(
        &self,
        request: &RemoteEasyconnectPairingExchange,
    ) -> Result<RemoteEasyconnectPairingRecord, RemoteEasyconnectPairingStoreError>;

    fn commit_exchange(
        &self,
        request: RemoteEasyconnectPairingExchange,
    ) -> Result<RemoteEasyconnectPairingRecord, RemoteEasyconnectPairingStoreError>;
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct RemoteEasyconnectPairingRecord {
    pub pairing_id: String,
    /// Random, opaque, one-purpose reference permitted in a browser URL.
    /// Empty only on expired pre-handoff records retained for client polling.
    #[serde(default)]
    pub browser_handoff_reference: String,
    pub client_name: String,
    #[serde(default)]
    pub callback_url: Option<String>,
    #[serde(default)]
    pub completion_mode: crate::api::RemoteEasyconnectCompletionMode,
    pub requested_object_store: Option<String>,
    pub requested_session_lifetime_seconds: Option<u64>,
    pub client_request_id: Option<String>,
    pub created_at_utc: String,
    pub expires_at_utc: String,
    pub approval: Option<RemoteEasyconnectPairingApproval>,
    pub exchanged_at_utc: Option<String>,
}

impl RemoteEasyconnectPairingRecord {
    pub fn validate(&self) -> Result<(), RemoteEasyconnectPairingStoreError> {
        require_non_blank("pairing_id", &self.pairing_id)?;
        crate::api::RemoteEasyconnectCreatePairingRequest {
            client_name: self.client_name.clone(),
            callback_url: self.callback_url.clone(),
            completion_mode: self.completion_mode,
            requested_object_store: self.requested_object_store.clone(),
            requested_session_lifetime_seconds: self.requested_session_lifetime_seconds,
            client_request_id: self.client_request_id.clone(),
        }
        .validate()
        .map_err(|_| {
            self.invalid_record("persisted request violates the pairing creation contract")
        })?;
        let created = canonical_seconds("created_at_utc", &self.created_at_utc)?;
        let expires = canonical_seconds("expires_at_utc", &self.expires_at_utc)?;
        if !expires
            .checked_sub(created)
            .and_then(|duration| u64::try_from(duration).ok())
            .is_some_and(|duration| {
                duration > 0 && duration <= REMOTE_EASYCONNECT_PAIRING_TTL_SECONDS
            })
        {
            return Err(self.invalid_record("pairing lifetime is outside the server-owned bound"));
        }
        if let Some(approval) = &self.approval {
            approval.validate()?;
            self.validate_approval_binding(approval)?;
        }
        if let Some(exchange) = self.exchanged_at_utc.as_deref() {
            let exchanged = canonical_seconds("exchanged_at_utc", exchange)?;
            let approval_end = self
                .approval
                .as_ref()
                .map(|approval| {
                    canonical_seconds("approval_expires_at_utc", &approval.approval_expires_at_utc)
                })
                .transpose()?;
            if exchanged < created
                || exchanged >= expires
                || approval_end.is_some_and(|end| exchanged >= end)
            {
                return Err(
                    self.invalid_record("exchange time is outside the original pairing approval")
                );
            }
        }
        Ok(())
    }

    fn invalid_record(&self, message: &str) -> RemoteEasyconnectPairingStoreError {
        RemoteEasyconnectPairingStoreError::InvalidRecord {
            pairing_id: self.pairing_id.clone(),
            message: message.to_string(),
        }
    }

    fn validate_approval_binding(
        &self,
        approval: &RemoteEasyconnectPairingApproval,
    ) -> Result<(), RemoteEasyconnectPairingStoreError> {
        if approval.pairing_id != self.pairing_id {
            return Err(
                RemoteEasyconnectPairingStoreError::ApprovalPairingMismatch {
                    pairing_id: self.pairing_id.clone(),
                    approval_pairing_id: approval.pairing_id.clone(),
                },
            );
        }
        // The passwordless host route already requires an explicit selected
        // ObjectStore for Pistis. Do not allow persisted absence to bypass it;
        // the optional legacy standalone request contract is unchanged.
        if approval.context.auth_provider == crate::api::RemoteEasyconnectAuthProvider::Pistis
            && self.requested_object_store.is_none()
        {
            return Err(
                self.invalid_record("Pistis approval requires the original selected ObjectStore")
            );
        }
        if let Some(requested) = self.requested_object_store.as_deref() {
            if approval.context.allowed_object_stores.len() != 1
                || approval.context.allowed_object_stores[0].object_store != requested
            {
                return Err(
                    RemoteEasyconnectPairingStoreError::RequestedObjectStoreMismatch {
                        pairing_id: self.pairing_id.clone(),
                        requested: requested.to_string(),
                    },
                );
            }
        }
        // Approval's canonical expiry was checked by the approval validator.
        // The original approval producer clamps it to these two bounds.
        let approval_end =
            canonical_seconds("approval_expires_at_utc", &approval.approval_expires_at_utc)?;
        let created = canonical_seconds("created_at_utc", &self.created_at_utc)?;
        let pairing_end = canonical_seconds("expires_at_utc", &self.expires_at_utc)?;
        let host_end = canonical_seconds(
            "host_session_expires_at_utc",
            &approval.context.host_session_expires_at_utc,
        )?;
        if approval_end <= created || approval_end > pairing_end || approval_end > host_end {
            return Err(
                self.invalid_record("approval expiry exceeds its original pairing or host bound")
            );
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct RemoteEasyconnectPairingApproval {
    pub pairing_id: String,
    pub context: RemoteEasyconnectApprovalContext,
    pub approval_expires_at_utc: String,
    pub exchange_code: String,
}

impl RemoteEasyconnectPairingApproval {
    pub fn validate(&self) -> Result<(), RemoteEasyconnectPairingStoreError> {
        require_non_blank("pairing_id", &self.pairing_id)?;
        canonical_seconds("approval_expires_at_utc", &self.approval_expires_at_utc)?;
        canonical_seconds(
            "host_session_expires_at_utc",
            &self.context.host_session_expires_at_utc,
        )?;
        require_non_blank("exchange_code", &self.exchange_code)?;
        self.context.validate().map_err(|error| {
            RemoteEasyconnectPairingStoreError::InvalidApprovalContext {
                pairing_id: self.pairing_id.clone(),
                message: error.to_string(),
            }
        })?;
        Ok(())
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RemoteEasyconnectPairingExchange {
    pub pairing_id: String,
    pub exchange_code: String,
    pub exchanged_at_utc: String,
}

#[derive(Debug)]
pub struct FileBackedRemoteEasyconnectPairingStore {
    path: PathBuf,
    lock: Mutex<()>,
    max_live_pairings: usize,
}

impl FileBackedRemoteEasyconnectPairingStore {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self {
            path: path.into(),
            lock: Mutex::new(()),
            max_live_pairings: REMOTE_EASYCONNECT_MAX_LIVE_PAIRINGS,
        }
    }

    #[cfg(test)]
    fn with_max_live_pairings(path: impl Into<PathBuf>, max_live_pairings: usize) -> Self {
        Self {
            path: path.into(),
            lock: Mutex::new(()),
            max_live_pairings,
        }
    }
}

fn pairing_status(
    pairing: &RemoteEasyconnectPairingRecord,
    now_utc: &str,
) -> Result<RemoteEasyconnectPairingStatusResponse, RemoteEasyconnectPairingStoreError> {
    // Validate the same persisted record before comparing any timestamps or
    // revealing the browser/CLI exchange capability.
    pairing.validate()?;
    let now = canonical_seconds("now_utc", now_utc)?;
    if now < canonical_seconds("created_at_utc", &pairing.created_at_utc)? {
        return Err(pairing.invalid_record("pairing has not yet been created"));
    }
    let approval_end = pairing
        .approval
        .as_ref()
        .map(|approval| {
            canonical_seconds("approval_expires_at_utc", &approval.approval_expires_at_utc)
        })
        .transpose()?;
    let approval_expired = approval_end.is_some_and(|end| end <= now);
    let pairing_end = canonical_seconds("expires_at_utc", &pairing.expires_at_utc)?;
    let state = if pairing.exchanged_at_utc.is_some() {
        RemoteEasyconnectPairingState::Exchanged
    } else if pairing_end <= now || approval_expired {
        RemoteEasyconnectPairingState::Expired
    } else if pairing.approval.is_some() {
        RemoteEasyconnectPairingState::Approved
    } else {
        RemoteEasyconnectPairingState::Pending
    };
    Ok(RemoteEasyconnectPairingStatusResponse {
        pairing_id: pairing.pairing_id.clone(),
        state,
        expires_at_utc: pairing.expires_at_utc.clone(),
        requested_object_store: pairing.requested_object_store.clone(),
        completion_mode: pairing.completion_mode,
        exchange_code: if state == RemoteEasyconnectPairingState::Approved {
            pairing
                .approval
                .as_ref()
                .map(|approval| approval.exchange_code.clone())
        } else {
            None
        },
    })
}

impl RemoteEasyconnectPairingStore for FileBackedRemoteEasyconnectPairingStore {
    fn create(
        &self,
        pairing: RemoteEasyconnectPairingRecord,
    ) -> Result<(), RemoteEasyconnectPairingStoreError> {
        pairing.validate()?;
        let _guard = self.lock.lock().expect("pairing store lock poisoned");
        let mut store = read_store(&self.path)?;
        store.create(pairing, self.max_live_pairings)?;
        write_store(&self.path, &store)
    }

    fn approve(
        &self,
        mut approval: RemoteEasyconnectPairingApproval,
        approved_at_utc: &str,
    ) -> Result<RemoteEasyconnectPairingRecord, RemoteEasyconnectPairingStoreError> {
        approval.validate()?;
        let approved_at = canonical_seconds("approved_at_utc", approved_at_utc)?;
        let _guard = self.lock.lock().expect("pairing store lock poisoned");
        let mut store = read_store(&self.path)?;
        let Some(pairing) = store.pairing_mut(&approval.pairing_id) else {
            return Err(RemoteEasyconnectPairingStoreError::PairingNotFound {
                pairing_id: approval.pairing_id,
            });
        };
        ensure_pairing_usable(pairing, approved_at_utc)?;
        let host_expiry = canonical_seconds(
            "host_session_expires_at_utc",
            &approval.context.host_session_expires_at_utc,
        )?;
        if host_expiry <= approved_at {
            return Err(RemoteEasyconnectPairingStoreError::ApprovalExpired {
                pairing_id: pairing.pairing_id.clone(),
                expired_at_utc: approval.context.host_session_expires_at_utc.clone(),
            });
        }
        let approval_expiry =
            canonical_seconds("approval_expires_at_utc", &approval.approval_expires_at_utc)?
                .min(canonical_seconds(
                    "expires_at_utc",
                    &pairing.expires_at_utc,
                )?)
                .min(host_expiry);
        approval.approval_expires_at_utc =
            dasobjectstore_core::utc::format_utc_timestamp_seconds(approval_expiry);
        pairing.validate_approval_binding(&approval)?;
        if approval_expiry <= approved_at {
            return Err(RemoteEasyconnectPairingStoreError::ApprovalExpired {
                pairing_id: pairing.pairing_id.clone(),
                expired_at_utc: approval.approval_expires_at_utc,
            });
        }
        pairing.approval = Some(approval);
        let approved = pairing.clone();
        write_store(&self.path, &store)?;
        Ok(approved)
    }

    fn status(
        &self,
        pairing_id: &str,
        now_utc: &str,
    ) -> Result<RemoteEasyconnectPairingStatusResponse, RemoteEasyconnectPairingStoreError> {
        require_non_blank("pairing_id", pairing_id)?;
        canonical_seconds("now_utc", now_utc)?;
        let _guard = self.lock.lock().expect("pairing store lock poisoned");
        let store = read_store(&self.path)?;
        let Some(pairing) = store
            .pairings
            .iter()
            .find(|pairing| pairing.pairing_id == pairing_id)
        else {
            return Err(RemoteEasyconnectPairingStoreError::PairingNotFound {
                pairing_id: pairing_id.to_string(),
            });
        };
        pairing_status(pairing, now_utc)
    }

    fn status_by_browser_handoff(
        &self,
        browser_handoff_reference: &str,
        now_utc: &str,
    ) -> Result<RemoteEasyconnectPairingStatusResponse, RemoteEasyconnectPairingStoreError> {
        require_non_blank("browser_handoff_reference", browser_handoff_reference)?;
        canonical_seconds("now_utc", now_utc)?;
        let _guard = self.lock.lock().expect("pairing store lock poisoned");
        let store = read_store(&self.path)?;
        let pairing = store
            .pairings
            .iter()
            .find(|pairing| pairing.browser_handoff_reference == browser_handoff_reference)
            .ok_or(RemoteEasyconnectPairingStoreError::BrowserHandoffUnavailable)?;
        let status = pairing_status(pairing, now_utc)?;
        if status.state != RemoteEasyconnectPairingState::Pending {
            return Err(RemoteEasyconnectPairingStoreError::BrowserHandoffUnavailable);
        }
        Ok(status)
    }

    fn prepare_exchange(
        &self,
        request: &RemoteEasyconnectPairingExchange,
    ) -> Result<RemoteEasyconnectPairingRecord, RemoteEasyconnectPairingStoreError> {
        validate_exchange_request(request)?;
        let _guard = self.lock.lock().expect("pairing store lock poisoned");
        let store = read_store(&self.path)?;
        let Some(pairing) = store
            .pairings
            .iter()
            .find(|pairing| pairing.pairing_id == request.pairing_id)
        else {
            return Err(RemoteEasyconnectPairingStoreError::PairingNotFound {
                pairing_id: request.pairing_id.clone(),
            });
        };
        validate_exchange(pairing, request)?;
        Ok(pairing.clone())
    }

    fn commit_exchange(
        &self,
        request: RemoteEasyconnectPairingExchange,
    ) -> Result<RemoteEasyconnectPairingRecord, RemoteEasyconnectPairingStoreError> {
        validate_exchange_request(&request)?;
        let _guard = self.lock.lock().expect("pairing store lock poisoned");
        let mut store = read_store(&self.path)?;
        let Some(pairing) = store.pairing_mut(&request.pairing_id) else {
            return Err(RemoteEasyconnectPairingStoreError::PairingNotFound {
                pairing_id: request.pairing_id,
            });
        };
        validate_exchange(pairing, &request)?;
        pairing.exchanged_at_utc = Some(request.exchanged_at_utc);
        let exchanged = pairing.clone();
        write_store(&self.path, &store)?;
        Ok(exchanged)
    }
}

fn validate_exchange_request(
    request: &RemoteEasyconnectPairingExchange,
) -> Result<(), RemoteEasyconnectPairingStoreError> {
    require_non_blank("pairing_id", &request.pairing_id)?;
    require_non_blank("exchange_code", &request.exchange_code)?;
    canonical_seconds("exchanged_at_utc", &request.exchanged_at_utc).map(|_| ())
}

fn validate_exchange(
    pairing: &RemoteEasyconnectPairingRecord,
    request: &RemoteEasyconnectPairingExchange,
) -> Result<(), RemoteEasyconnectPairingStoreError> {
    ensure_pairing_usable(pairing, &request.exchanged_at_utc)?;
    let Some(approval) = &pairing.approval else {
        return Err(RemoteEasyconnectPairingStoreError::PairingNotApproved {
            pairing_id: request.pairing_id.clone(),
        });
    };
    if approval.exchange_code != request.exchange_code {
        return Err(RemoteEasyconnectPairingStoreError::ExchangeCodeMismatch {
            pairing_id: request.pairing_id.clone(),
        });
    }
    if canonical_seconds("approval_expires_at_utc", &approval.approval_expires_at_utc)?
        <= canonical_seconds("exchanged_at_utc", &request.exchanged_at_utc)?
    {
        return Err(RemoteEasyconnectPairingStoreError::ApprovalExpired {
            pairing_id: pairing.pairing_id.clone(),
            expired_at_utc: approval.approval_expires_at_utc.clone(),
        });
    }
    Ok(())
}

#[derive(Debug)]
pub enum RemoteEasyconnectPairingStoreError {
    Io {
        path: PathBuf,
        source: io::Error,
    },
    Json {
        path: PathBuf,
        message: String,
    },
    BlankField {
        field: &'static str,
    },
    InvalidTimestamp {
        field: &'static str,
    },
    InvalidGrant {
        pairing_id: String,
        message: String,
    },
    InvalidRecord {
        pairing_id: String,
        message: String,
    },
    InvalidApprovalContext {
        pairing_id: String,
        message: String,
    },
    PairingAlreadyExists {
        pairing_id: String,
    },
    CapacityExceeded {
        max_live_pairings: usize,
    },
    ApprovalPairingMismatch {
        pairing_id: String,
        approval_pairing_id: String,
    },
    PairingNotFound {
        pairing_id: String,
    },
    /// Deliberately contains no handoff reference: browser-visible failures
    /// must not disclose opaque URL capabilities.
    BrowserHandoffUnavailable,
    PairingNotApproved {
        pairing_id: String,
    },
    PairingExpired {
        pairing_id: String,
        expired_at_utc: String,
    },
    ApprovalExpired {
        pairing_id: String,
        expired_at_utc: String,
    },
    PairingAlreadyExchanged {
        pairing_id: String,
        exchanged_at_utc: String,
    },
    ExchangeCodeMismatch {
        pairing_id: String,
    },
    RequestedObjectStoreMismatch {
        pairing_id: String,
        requested: String,
    },
}

impl std::fmt::Display for RemoteEasyconnectPairingStoreError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io { path, source } => {
                write!(
                    formatter,
                    "remote easyconnect pairing store IO failed at {}: {source}",
                    path.display()
                )
            }
            Self::Json { path, message } => {
                write!(
                    formatter,
                    "remote easyconnect pairing store JSON failed at {}: {message}",
                    path.display()
                )
            }
            Self::BlankField { field } => write!(formatter, "{field} must not be blank"),
            Self::InvalidTimestamp { field } => write!(formatter, "{field} must be canonical UTC"),
            Self::InvalidGrant {
                pairing_id,
                message,
            } => write!(
                formatter,
                "pairing {pairing_id} has invalid object store grant: {message}"
            ),
            Self::InvalidRecord {
                pairing_id,
                message,
            } => write!(formatter, "pairing {pairing_id} is invalid: {message}"),
            Self::InvalidApprovalContext {
                pairing_id,
                message,
            } => write!(
                formatter,
                "pairing {pairing_id} has invalid approval context: {message}"
            ),
            Self::PairingAlreadyExists { pairing_id } => {
                write!(formatter, "remote easyconnect pairing {pairing_id} already exists")
            }
            Self::CapacityExceeded { max_live_pairings } => write!(
                formatter,
                "remote easyconnect pairing store admits at most {max_live_pairings} live pairings"
            ),
            Self::ApprovalPairingMismatch {
                pairing_id,
                approval_pairing_id,
            } => write!(
                formatter,
                "pairing {pairing_id} cannot store approval for {approval_pairing_id}"
            ),
            Self::PairingNotFound { pairing_id } => {
                write!(
                    formatter,
                    "remote easyconnect pairing {pairing_id} was not found"
                )
            }
            Self::BrowserHandoffUnavailable => {
                formatter.write_str("remote easyconnect browser handoff is unavailable")
            }
            Self::PairingNotApproved { pairing_id } => {
                write!(
                    formatter,
                    "remote easyconnect pairing {pairing_id} has not been approved"
                )
            }
            Self::PairingExpired {
                pairing_id,
                expired_at_utc,
            } => write!(
                formatter,
                "remote easyconnect pairing {pairing_id} expired at {expired_at_utc}"
            ),
            Self::ApprovalExpired {
                pairing_id,
                expired_at_utc,
            } => write!(
                formatter,
                "remote easyconnect pairing {pairing_id} approval expired at {expired_at_utc}"
            ),
            Self::PairingAlreadyExchanged {
                pairing_id,
                exchanged_at_utc,
            } => write!(
                formatter,
                "remote easyconnect pairing {pairing_id} was already exchanged at {exchanged_at_utc}"
            ),
            Self::ExchangeCodeMismatch { pairing_id } => write!(
                formatter,
                "remote easyconnect pairing {pairing_id} exchange code did not match"
            ),
            Self::RequestedObjectStoreMismatch {
                pairing_id,
                requested,
            } => write!(
                formatter,
                "remote easyconnect pairing {pairing_id} may approve only requested ObjectStore {requested}"
            ),
        }
    }
}

impl std::error::Error for RemoteEasyconnectPairingStoreError {}

#[derive(Debug, Deserialize, Serialize)]
struct RemoteEasyconnectPairingStoreFile {
    schema_version: u16,
    pairings: Vec<RemoteEasyconnectPairingRecord>,
}

impl Default for RemoteEasyconnectPairingStoreFile {
    fn default() -> Self {
        Self {
            schema_version: REMOTE_EASYCONNECT_PAIRING_SCHEMA,
            pairings: Vec::new(),
        }
    }
}

impl RemoteEasyconnectPairingStoreFile {
    fn pairing_mut(&mut self, pairing_id: &str) -> Option<&mut RemoteEasyconnectPairingRecord> {
        self.pairings
            .iter_mut()
            .find(|pairing| pairing.pairing_id == pairing_id)
    }

    fn create(
        &mut self,
        pairing: RemoteEasyconnectPairingRecord,
        max_live_pairings: usize,
    ) -> Result<(), RemoteEasyconnectPairingStoreError> {
        if self
            .pairings
            .iter()
            .any(|stored| stored.pairing_id == pairing.pairing_id)
        {
            return Err(RemoteEasyconnectPairingStoreError::PairingAlreadyExists {
                pairing_id: pairing.pairing_id,
            });
        }
        self.prune_terminal(&pairing.created_at_utc);
        if let Some(request_id) = pairing.client_request_id.as_deref() {
            self.pairings.retain(|stored| {
                stored.client_request_id.as_deref() != Some(request_id)
                    || stored.approval.is_some()
                    || stored.exchanged_at_utc.is_some()
            });
        }
        if self.pairings.len() >= max_live_pairings {
            return Err(RemoteEasyconnectPairingStoreError::CapacityExceeded { max_live_pairings });
        }
        self.pairings.push(pairing);
        Ok(())
    }

    fn prune_terminal(&mut self, now_utc: &str) {
        let seconds = |value: &str| canonical_seconds("retained_expiry", value).ok();
        let Some(now) = seconds(now_utc) else {
            return;
        };
        self.pairings.retain(|pairing| {
            pairing.exchanged_at_utc.is_none()
                && seconds(&pairing.expires_at_utc).is_none_or(|expires| expires > now)
                && pairing.approval.as_ref().is_none_or(|approval| {
                    seconds(&approval.approval_expires_at_utc).is_none_or(|expires| expires > now)
                })
        });
    }
}

fn read_store(
    path: &Path,
) -> Result<RemoteEasyconnectPairingStoreFile, RemoteEasyconnectPairingStoreError> {
    match fs::read_to_string(path) {
        Ok(raw) => {
            serde_json::from_str(&raw).map_err(|error| RemoteEasyconnectPairingStoreError::Json {
                path: path.to_path_buf(),
                message: error.to_string(),
            })
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            Ok(RemoteEasyconnectPairingStoreFile::default())
        }
        Err(source) => Err(RemoteEasyconnectPairingStoreError::Io {
            path: path.to_path_buf(),
            source,
        }),
    }
}

fn write_store(
    path: &Path,
    store: &RemoteEasyconnectPairingStoreFile,
) -> Result<(), RemoteEasyconnectPairingStoreError> {
    let parent = path
        .parent()
        .ok_or_else(|| RemoteEasyconnectPairingStoreError::Io {
            path: path.to_path_buf(),
            source: io::Error::new(io::ErrorKind::InvalidInput, "pairing store has no parent"),
        })?;
    fs::create_dir_all(parent).map_err(|source| RemoteEasyconnectPairingStoreError::Io {
        path: parent.to_path_buf(),
        source,
    })?;
    #[cfg(unix)]
    fs::set_permissions(parent, fs::Permissions::from_mode(0o700)).map_err(|source| {
        RemoteEasyconnectPairingStoreError::Io {
            path: parent.to_path_buf(),
            source,
        }
    })?;
    let encoded = serde_json::to_vec_pretty(store).map_err(|error| {
        RemoteEasyconnectPairingStoreError::Json {
            path: path.to_path_buf(),
            message: error.to_string(),
        }
    })?;
    let temporary = parent.join(format!(
        ".{}.tmp-{}-{}",
        path.file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("pairings"),
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or_default()
    ));
    let mut options = OpenOptions::new();
    options.create_new(true).write(true);
    #[cfg(unix)]
    options.mode(0o600);
    let mut file =
        options
            .open(&temporary)
            .map_err(|source| RemoteEasyconnectPairingStoreError::Io {
                path: temporary.clone(),
                source,
            })?;
    file.write_all(&encoded)
        .and_then(|_| file.sync_all())
        .map_err(|source| RemoteEasyconnectPairingStoreError::Io {
            path: temporary.clone(),
            source,
        })?;
    drop(file);
    fs::rename(&temporary, path).map_err(|source| RemoteEasyconnectPairingStoreError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    #[cfg(unix)]
    fs::set_permissions(path, fs::Permissions::from_mode(0o600)).map_err(|source| {
        RemoteEasyconnectPairingStoreError::Io {
            path: path.to_path_buf(),
            source,
        }
    })?;
    File::open(parent)
        .and_then(|directory| directory.sync_all())
        .map_err(|source| RemoteEasyconnectPairingStoreError::Io {
            path: parent.to_path_buf(),
            source,
        })
}

fn ensure_pairing_usable(
    pairing: &RemoteEasyconnectPairingRecord,
    now_utc: &str,
) -> Result<(), RemoteEasyconnectPairingStoreError> {
    pairing.validate()?;
    let now = canonical_seconds("now_utc", now_utc)?;
    if now < canonical_seconds("created_at_utc", &pairing.created_at_utc)? {
        return Err(pairing.invalid_record("pairing has not yet been created"));
    }
    if canonical_seconds("expires_at_utc", &pairing.expires_at_utc)? <= now {
        return Err(RemoteEasyconnectPairingStoreError::PairingExpired {
            pairing_id: pairing.pairing_id.clone(),
            expired_at_utc: pairing.expires_at_utc.clone(),
        });
    }
    if let Some(exchanged_at_utc) = &pairing.exchanged_at_utc {
        return Err(
            RemoteEasyconnectPairingStoreError::PairingAlreadyExchanged {
                pairing_id: pairing.pairing_id.clone(),
                exchanged_at_utc: exchanged_at_utc.clone(),
            },
        );
    }
    Ok(())
}

fn require_non_blank(
    field: &'static str,
    value: &str,
) -> Result<(), RemoteEasyconnectPairingStoreError> {
    if value.trim().is_empty() {
        return Err(RemoteEasyconnectPairingStoreError::BlankField { field });
    }
    Ok(())
}

fn canonical_seconds(
    field: &'static str,
    value: &str,
) -> Result<i64, RemoteEasyconnectPairingStoreError> {
    dasobjectstore_core::utc::parse_canonical_utc_timestamp_seconds(value)
        .filter(|seconds| dasobjectstore_core::utc::format_utc_timestamp_seconds(*seconds) == value)
        .ok_or(RemoteEasyconnectPairingStoreError::InvalidTimestamp { field })
}

pub fn session_credentials_from_store_credentials(
    credential: dasobjectstore_object_service::StoreServiceCredential,
) -> RemoteEasyconnectSessionCredentials {
    RemoteEasyconnectSessionCredentials {
        access_key_id: credential.access_key_id,
        secret_access_key: credential.secret_access_key.expose_secret().to_string(),
        session_token: None,
    }
}

#[cfg(test)]
mod tests {
    use super::{
        read_store, write_store, FileBackedRemoteEasyconnectPairingStore,
        RemoteEasyconnectPairingApproval, RemoteEasyconnectPairingRecord,
        RemoteEasyconnectPairingStore, RemoteEasyconnectPairingStoreError,
        RemoteEasyconnectPairingStoreFile, REMOTE_EASYCONNECT_PAIRING_SCHEMA,
    };
    use crate::api::{
        remote_easyconnect_control_operations, RemoteEasyconnectApprovalContext,
        RemoteEasyconnectAuthProvider, RemoteEasyconnectObjectStoreGrant,
        REMOTE_EASYCONNECT_DEFAULT_CONTROL_PREFIX,
    };
    use std::fs;
    #[cfg(unix)]
    use std::os::unix::fs::PermissionsExt;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    fn root() -> PathBuf {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let root = std::env::var_os("DASOBJECTSTORE_CODEX_VALIDATION_ROOT")
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME")
                    .map(|home| PathBuf::from(home).join(".dasobjectstore-codex-validation"))
            })
            .unwrap_or_else(std::env::temp_dir)
            .join(format!(
                "remote-pairings-persistence-{}-{}",
                std::process::id(),
                COUNTER.fetch_add(1, Ordering::Relaxed)
            ));
        fs::create_dir_all(&root).expect("fixture root");
        root
    }

    #[test]
    fn pairing_store_persistence_uses_atomic_final_path_without_temp_files() {
        let root = root();
        let path = root.join("nested/pairings.json");
        let store = RemoteEasyconnectPairingStoreFile {
            schema_version: REMOTE_EASYCONNECT_PAIRING_SCHEMA,
            pairings: Vec::new(),
        };
        write_store(&path, &store).expect("persist pairing store");
        assert!(path.is_file());
        let entries = fs::read_dir(path.parent().expect("parent"))
            .expect("read parent")
            .collect::<Result<Vec<_>, _>>()
            .expect("entries");
        assert_eq!(entries.len(), 1);
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[test]
    fn approval_cannot_substitute_the_requested_object_store() {
        let root = root();
        let store = FileBackedRemoteEasyconnectPairingStore::new(root.join("pairings.json"));
        store
            .create(RemoteEasyconnectPairingRecord {
                pairing_id: "pairing-1".to_string(),
                browser_handoff_reference: "handoff-test-1".to_string(),
                client_name: "remote CLI".to_string(),
                callback_url: Some(
                    "http://127.0.0.1:49152/products/dasobjectstore/remote/easyconnect/callback"
                        .to_string(),
                ),
                completion_mode: crate::api::RemoteEasyconnectCompletionMode::Callback,
                requested_object_store: Some("requested-store".to_string()),
                requested_session_lifetime_seconds: None,
                client_request_id: Some("request-1".to_string()),
                created_at_utc: "2026-07-28T10:00:00Z".to_string(),
                expires_at_utc: "2026-07-28T10:05:00Z".to_string(),
                approval: None,
                exchanged_at_utc: None,
            })
            .expect("pairing is stored");
        let error = store
            .approve(
                RemoteEasyconnectPairingApproval {
                    pairing_id: "pairing-1".to_string(),
                    context: RemoteEasyconnectApprovalContext {
                        authority_id: "authority-1".to_string(),
                        principal_id: "principal-1".to_string(),
                        session_id: "session-1".to_string(),
                        auth_provider: RemoteEasyconnectAuthProvider::Pistis,
                        allowed_object_stores: vec![RemoteEasyconnectObjectStoreGrant {
                            object_store: "different-store".to_string(),
                            bucket: "bucket".to_string(),
                            can_read: true,
                            can_write: true,
                            writer_group: Some("writers".to_string()),
                            object_type: "store_scoped_session".to_string(),
                            control_operations: remote_easyconnect_control_operations(true),
                            allowed_prefixes: vec![
                                REMOTE_EASYCONNECT_DEFAULT_CONTROL_PREFIX.to_string()
                            ],
                        }],
                        host_session_expires_at_utc: "2026-07-28T10:04:00Z".to_string(),
                        correlation_id: "correlation-1".to_string(),
                        audit_identity: "pistis:principal-1".to_string(),
                    },
                    approval_expires_at_utc: "2026-07-28T10:04:00Z".to_string(),
                    exchange_code: "exchange-secret".to_string(),
                },
                "2026-07-28T10:01:00Z",
            )
            .expect_err("store substitution must fail");
        assert!(matches!(
            error,
            RemoteEasyconnectPairingStoreError::RequestedObjectStoreMismatch { .. }
        ));
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[test]
    fn collision_safe_create_never_overwrites_an_existing_pairing() {
        let root = root();
        let store = FileBackedRemoteEasyconnectPairingStore::new(root.join("pairings.json"));
        let pairing = pairing("pairing-random-capability");
        store
            .create(pairing.clone())
            .expect("first create succeeds");
        assert!(matches!(
            store.create(pairing).expect_err("collision must fail"),
            RemoteEasyconnectPairingStoreError::PairingAlreadyExists { .. }
        ));
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[test]
    fn capacity_rejects_new_live_pairings_after_restart() {
        let root = root();
        let path = root.join("pairings.json");
        FileBackedRemoteEasyconnectPairingStore::with_max_live_pairings(&path, 2)
            .create(pairing("pairing-1"))
            .expect("first pairing");
        FileBackedRemoteEasyconnectPairingStore::with_max_live_pairings(&path, 2)
            .create(pairing("pairing-2"))
            .expect("second pairing after restart");

        let error = FileBackedRemoteEasyconnectPairingStore::with_max_live_pairings(&path, 2)
            .create(pairing("pairing-3"))
            .expect_err("third live pairing must be rejected");
        assert!(matches!(
            error,
            RemoteEasyconnectPairingStoreError::CapacityExceeded {
                max_live_pairings: 2
            }
        ));
        assert_eq!(read_store(&path).expect("store").pairings.len(), 2);
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[test]
    fn admission_prunes_terminal_and_expired_rows_after_restart() {
        let root = root();
        let path = root.join("pairings.json");
        let mut expired = pairing("expired");
        expired.expires_at_utc = "2026-07-28T09:59:59Z".to_string();
        let mut exchanged = pairing("exchanged");
        exchanged.exchanged_at_utc = Some("2026-07-28T10:01:00Z".to_string());
        let mut approval_expired = pairing("approval-expired");
        approval_expired.approval = Some(approval("approval-expired", "requested-store"));
        approval_expired
            .approval
            .as_mut()
            .expect("approval")
            .approval_expires_at_utc = "2026-07-28T09:59:59Z".to_string();
        write_store(
            &path,
            &RemoteEasyconnectPairingStoreFile {
                schema_version: REMOTE_EASYCONNECT_PAIRING_SCHEMA,
                pairings: vec![pairing("still-live"), expired, exchanged, approval_expired],
            },
        )
        .expect("seed store");

        FileBackedRemoteEasyconnectPairingStore::with_max_live_pairings(&path, 2)
            .create(pairing("new-live"))
            .expect("terminal rows release admission capacity");
        let stored = read_store(&path).expect("reloaded store");
        let ids = stored
            .pairings
            .iter()
            .map(|pairing| pairing.pairing_id.as_str())
            .collect::<Vec<_>>();
        assert_eq!(ids, ["still-live", "new-live"]);
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[test]
    fn fresh_request_mint_supersedes_only_the_prior_pending_pairing() {
        let root = root();
        let path = root.join("pairings.json");
        let store = FileBackedRemoteEasyconnectPairingStore::new(&path);
        let mut first = pairing("pairing-old");
        first.client_request_id = Some("login:stephen@example.com:allele-anchor".to_string());
        store.create(first).expect("first pending mint");
        let mut replacement = pairing("pairing-new");
        replacement.client_request_id = Some("login:stephen@example.com:allele-anchor".to_string());
        store.create(replacement).expect("replacement mint");

        let stored = read_store(&path).expect("stored pairings");
        assert_eq!(stored.pairings.len(), 1);
        assert_eq!(stored.pairings[0].pairing_id, "pairing-new");
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[cfg(unix)]
    #[test]
    fn persistence_repairs_pairing_directory_and_file_modes() {
        let root = root();
        let path = root.join("nested/pairings.json");
        let store = FileBackedRemoteEasyconnectPairingStore::new(&path);
        store.create(pairing("pairing-1")).expect("first pairing");
        fs::set_permissions(
            path.parent().expect("parent"),
            fs::Permissions::from_mode(0o755),
        )
        .expect("relax parent mode");
        fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).expect("relax file mode");

        store.create(pairing("pairing-2")).expect("rewrite store");
        assert_eq!(
            fs::metadata(path.parent().expect("parent"))
                .expect("parent metadata")
                .permissions()
                .mode()
                & 0o777,
            0o700
        );
        assert_eq!(
            fs::metadata(&path)
                .expect("file metadata")
                .permissions()
                .mode()
                & 0o777,
            0o600
        );
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[test]
    fn prepare_exchange_does_not_consume_before_the_session_commit() {
        let root = root();
        let store = FileBackedRemoteEasyconnectPairingStore::new(root.join("pairings.json"));
        store.create(pairing("pairing-atomic")).expect("created");
        store
            .approve(
                approval("pairing-atomic", "requested-store"),
                "2099-07-28T10:01:00Z",
            )
            .expect("approved");
        let exchange = super::RemoteEasyconnectPairingExchange {
            pairing_id: "pairing-atomic".to_string(),
            exchange_code: "exchange-secret".to_string(),
            exchanged_at_utc: "2099-07-28T10:02:00Z".to_string(),
        };
        store
            .prepare_exchange(&exchange)
            .expect("preparation validates");
        assert_eq!(
            store
                .status("pairing-atomic", "2099-07-28T10:02:00Z")
                .expect("status")
                .state,
            crate::RemoteEasyconnectPairingState::Approved
        );
        store.commit_exchange(exchange).expect("commit consumes");
        assert_eq!(
            store
                .status("pairing-atomic", "2099-07-28T10:02:01Z")
                .expect("status")
                .state,
            crate::RemoteEasyconnectPairingState::Exchanged
        );
        fs::remove_dir_all(root).expect("cleanup");
    }

    fn pairing(pairing_id: &str) -> RemoteEasyconnectPairingRecord {
        RemoteEasyconnectPairingRecord {
            pairing_id: pairing_id.to_string(),
            browser_handoff_reference: format!("handoff-{pairing_id}"),
            client_name: "remote CLI".to_string(),
            callback_url: Some(
                "http://127.0.0.1:49152/products/dasobjectstore/remote/easyconnect/callback"
                    .to_string(),
            ),
            completion_mode: crate::api::RemoteEasyconnectCompletionMode::Callback,
            requested_object_store: Some("requested-store".to_string()),
            requested_session_lifetime_seconds: None,
            client_request_id: Some(format!("request-{pairing_id}")),
            created_at_utc: "2099-07-28T10:00:00Z".to_string(),
            expires_at_utc: "2099-07-28T10:05:00Z".to_string(),
            approval: None,
            exchanged_at_utc: None,
        }
    }

    fn approval(pairing_id: &str, object_store: &str) -> RemoteEasyconnectPairingApproval {
        RemoteEasyconnectPairingApproval {
            pairing_id: pairing_id.to_string(),
            context: RemoteEasyconnectApprovalContext {
                authority_id: "authority-1".to_string(),
                principal_id: "principal-1".to_string(),
                session_id: "session-1".to_string(),
                auth_provider: RemoteEasyconnectAuthProvider::Pistis,
                allowed_object_stores: vec![RemoteEasyconnectObjectStoreGrant {
                    object_store: object_store.to_string(),
                    bucket: "bucket".to_string(),
                    can_read: true,
                    can_write: true,
                    writer_group: Some("writers".to_string()),
                    object_type: "store_scoped_session".to_string(),
                    control_operations: remote_easyconnect_control_operations(true),
                    allowed_prefixes: vec![REMOTE_EASYCONNECT_DEFAULT_CONTROL_PREFIX.to_string()],
                }],
                host_session_expires_at_utc: "2099-07-28T10:04:00Z".to_string(),
                correlation_id: "correlation-1".to_string(),
                audit_identity: "pistis:principal-1".to_string(),
            },
            approval_expires_at_utc: "2099-07-28T10:03:00Z".to_string(),
            exchange_code: "exchange-secret".to_string(),
        }
    }

    #[test]
    fn persisted_pairing_grant_drift_cannot_release_or_consume_exchange() {
        let root = root();
        let path = root.join("pairings.json");
        let store = FileBackedRemoteEasyconnectPairingStore::new(&path);
        let exchange = super::RemoteEasyconnectPairingExchange {
            pairing_id: "persisted-pairing".into(),
            exchange_code: "exchange-secret".into(),
            exchanged_at_utc: "2099-07-28T10:02:00Z".into(),
        };

        // Model older or invalid persisted records, not an approved request.
        // File reload must not grant a different ObjectStore or disclose the
        // exchange capability, even if the stored approval code matches.
        let mut exact = pairing(&exchange.pairing_id);
        exact.approval = Some(approval(&exchange.pairing_id, "requested-store"));
        for drift in [
            "wrong-store",
            "extra-store",
            "missing-grant",
            "wrong-pairing",
            "missing-pistis-selection",
            "malformed-created",
            "noncanonical-signed-hour",
            "malformed-pairing-expiry",
            "malformed-approval-expiry",
            "malformed-host-expiry",
            "approval-past-pairing",
            "approval-past-host",
            "approval-before-created",
            "pairing-too-long",
            "pairing-nonpositive",
            "future-created",
            "malformed-exchange",
            "invalid-requested-duration",
        ] {
            let mut invalid = exact.clone();
            let approval = invalid.approval.as_mut().unwrap();
            match drift {
                "wrong-store" => {
                    approval.context.allowed_object_stores[0].object_store =
                        "different-store".into()
                }
                "extra-store" => {
                    let mut extra = approval.context.allowed_object_stores[0].clone();
                    extra.object_store = "different-store".into();
                    approval.context.allowed_object_stores.push(extra);
                }
                "missing-grant" => approval.context.allowed_object_stores.clear(),
                "wrong-pairing" => approval.pairing_id = "different-pairing".into(),
                "missing-pistis-selection" => invalid.requested_object_store = None,
                "malformed-created" => invalid.created_at_utc = "not-a-timestamp".into(),
                "noncanonical-signed-hour" => {
                    invalid.created_at_utc = "2099-07-28T+0:00:00Z".into()
                }
                "malformed-pairing-expiry" => invalid.expires_at_utc = "not-a-timestamp".into(),
                "malformed-approval-expiry" => {
                    approval.approval_expires_at_utc = "not-a-timestamp".into()
                }
                "malformed-host-expiry" => {
                    approval.context.host_session_expires_at_utc = "not-a-timestamp".into()
                }
                "approval-past-pairing" => {
                    approval.approval_expires_at_utc = "2099-07-28T10:05:01Z".into();
                    approval.context.host_session_expires_at_utc = "2099-07-28T10:06:00Z".into();
                }
                "approval-past-host" => {
                    approval.context.host_session_expires_at_utc = "2099-07-28T10:02:59Z".into()
                }
                "approval-before-created" => {
                    approval.approval_expires_at_utc = "2099-07-28T09:59:59Z".into()
                }
                "pairing-too-long" => invalid.expires_at_utc = "2099-07-28T10:05:01Z".into(),
                "pairing-nonpositive" => invalid.expires_at_utc = invalid.created_at_utc.clone(),
                "future-created" => {
                    invalid.created_at_utc = "2099-07-28T10:02:01Z".into();
                    invalid.expires_at_utc = "2099-07-28T10:07:01Z".into();
                }
                "malformed-exchange" => invalid.exchanged_at_utc = Some("not-a-timestamp".into()),
                "invalid-requested-duration" => {
                    invalid.requested_session_lifetime_seconds = Some(u64::MAX)
                }
                _ => unreachable!(),
            }
            write_store(
                &path,
                &RemoteEasyconnectPairingStoreFile {
                    schema_version: REMOTE_EASYCONNECT_PAIRING_SCHEMA,
                    pairings: vec![invalid],
                },
            )
            .unwrap();
            let before = fs::read(&path).unwrap();
            assert!(
                store
                    .status(&exchange.pairing_id, &exchange.exchanged_at_utc)
                    .is_err(),
                "{drift}"
            );
            assert!(store.prepare_exchange(&exchange).is_err(), "{drift}");
            assert!(store.commit_exchange(exchange.clone()).is_err(), "{drift}");
            assert_eq!(
                fs::read(&path).unwrap(),
                before,
                "{drift} changed persisted bytes"
            );
        }
        write_store(
            &path,
            &RemoteEasyconnectPairingStoreFile {
                schema_version: REMOTE_EASYCONNECT_PAIRING_SCHEMA,
                pairings: vec![exact.clone()],
            },
        )
        .unwrap();
        let expired = super::RemoteEasyconnectPairingExchange {
            exchanged_at_utc: "2099-07-28T10:03:00Z".into(),
            ..exchange.clone()
        };
        assert!(matches!(
            store.prepare_exchange(&expired),
            Err(RemoteEasyconnectPairingStoreError::ApprovalExpired { .. })
        ));
        assert_eq!(store.prepare_exchange(&exchange).unwrap(), exact);
        store.commit_exchange(exchange.clone()).unwrap();
        assert!(matches!(
            store.prepare_exchange(&exchange),
            Err(RemoteEasyconnectPairingStoreError::PairingAlreadyExchanged { .. })
        ));
        assert!(matches!(
            store.commit_exchange(exchange),
            Err(RemoteEasyconnectPairingStoreError::PairingAlreadyExchanged { .. })
        ));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn canonical_pairing_clock_and_legacy_standalone_selection_are_independent() {
        let root = root();
        let path = root.join("pairings.json");
        let store = FileBackedRemoteEasyconnectPairingStore::new(&path);
        let mut pending = pairing("legacy-optional");
        pending.requested_object_store = None;
        store.create(pending.clone()).unwrap();
        let before = fs::read(&path).unwrap();
        let approved = approval(&pending.pairing_id, "requested-store");
        assert!(store
            .approve(approved.clone(), "2099-07-28T10:01:00Z")
            .is_err());
        assert!(store
            .status_by_browser_handoff(&pending.browser_handoff_reference, "not-a-timestamp")
            .is_err());
        assert!(store
            .status_by_browser_handoff(&pending.browser_handoff_reference, "2099-07-28T09:59:59Z")
            .is_err());
        assert!(store
            .status(&pending.pairing_id, "not-a-timestamp")
            .is_err());
        assert!(store.approve(approved.clone(), "not-a-timestamp").is_err());
        assert_eq!(fs::read(&path).unwrap(), before);
        let mut standalone = approved;
        standalone.context.auth_provider =
            crate::api::RemoteEasyconnectAuthProvider::StandaloneLocalUser;
        assert!(
            store
                .approve(standalone.clone(), "2099-07-28T10:03:00Z")
                .is_err(),
            "already expired approval must never be written"
        );
        assert_eq!(fs::read(&path).unwrap(), before);
        store.approve(standalone, "2099-07-28T10:01:00Z").unwrap();
        let approved_bytes = fs::read(&path).unwrap();
        let request = super::RemoteEasyconnectPairingExchange {
            pairing_id: pending.pairing_id,
            exchange_code: "exchange-secret".into(),
            exchanged_at_utc: "not-a-timestamp".into(),
        };
        assert!(store.prepare_exchange(&request).is_err());
        assert!(store.commit_exchange(request).is_err());
        assert_eq!(fs::read(&path).unwrap(), approved_bytes);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn browser_handoff_is_opaque_pending_and_cannot_be_replayed() {
        let root = root();
        let store = FileBackedRemoteEasyconnectPairingStore::new(root.join("pairings.json"));
        store
            .create(pairing("handoff-pending"))
            .expect("pairing stored");

        let status = store
            .status_by_browser_handoff("handoff-handoff-pending", "2099-07-28T10:01:00Z")
            .expect("opaque handoff resolves while pending");
        assert_eq!(status.pairing_id, "handoff-pending");
        assert_eq!(
            status.requested_object_store.as_deref(),
            Some("requested-store")
        );
        assert!(matches!(
            store.status_by_browser_handoff("handoff-tampered", "2099-07-28T10:01:00Z"),
            Err(RemoteEasyconnectPairingStoreError::BrowserHandoffUnavailable)
        ));
        store
            .approve(
                approval("handoff-pending", "requested-store"),
                "2099-07-28T10:02:00Z",
            )
            .expect("approval stored");
        assert!(matches!(
            store.status_by_browser_handoff("handoff-handoff-pending", "2099-07-28T10:02:00Z"),
            Err(RemoteEasyconnectPairingStoreError::BrowserHandoffUnavailable)
        ));
        assert!(matches!(
            store.status_by_browser_handoff("handoff-handoff-pending", "2099-07-28T10:06:00Z"),
            Err(RemoteEasyconnectPairingStoreError::BrowserHandoffUnavailable)
        ));

        fs::remove_dir_all(root).expect("cleanup");
    }
}
