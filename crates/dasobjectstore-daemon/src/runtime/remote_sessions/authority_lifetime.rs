use super::{
    RemoteEasyconnectAuthProvider, RemoteEasyconnectPairedSessionRecord,
    RemoteEasyconnectPairedSessionStoreError,
};

pub(super) fn ensure_session_usable(
    session: &RemoteEasyconnectPairedSessionRecord,
    now_utc: &str,
) -> Result<(), RemoteEasyconnectPairedSessionStoreError> {
    validate_originating_authority_lifetime(session)?;
    let (issued, expires) = validate_session_timestamps(session)?;
    let now = canonical_utc_seconds("now_utc", now_utc)?;
    if now < issued {
        return Err(RemoteEasyconnectPairedSessionStoreError::InvalidTimestampOrder);
    }
    if let Some(revoked_at_utc) = &session.revoked_at_utc {
        return Err(RemoteEasyconnectPairedSessionStoreError::SessionRevoked {
            session_id: session.session_id.clone(),
            revoked_at_utc: revoked_at_utc.clone(),
        });
    }
    if expires <= now {
        return Err(RemoteEasyconnectPairedSessionStoreError::SessionExpired {
            session_id: session.session_id.clone(),
            expires_at_utc: session.expires_at_utc.clone(),
        });
    }
    Ok(())
}

/// Verify the exact persisted clock fields without imposing new formal identity
/// requirements on a valid legacy standalone S3 credential.
pub(super) fn validate_session_timestamps(
    session: &RemoteEasyconnectPairedSessionRecord,
) -> Result<(i64, i64), RemoteEasyconnectPairedSessionStoreError> {
    if let Some(revoked) = session.revoked_at_utc.as_deref() {
        canonical_utc_seconds("revoked_at_utc", revoked)?;
    }
    validate_session_window(
        &session.issued_at_utc,
        &session.expires_at_utc,
        &session.renew_after_utc,
    )
}

pub(super) fn validate_session_window(
    issued_at_utc: &str,
    expires_at_utc: &str,
    renew_after_utc: &str,
) -> Result<(i64, i64), RemoteEasyconnectPairedSessionStoreError> {
    let issued = canonical_utc_seconds("issued_at_utc", issued_at_utc)?;
    let expires = canonical_utc_seconds("expires_at_utc", expires_at_utc)?;
    let renew_after = canonical_utc_seconds("renew_after_utc", renew_after_utc)?;
    if !(issued <= renew_after && renew_after < expires) {
        return Err(RemoteEasyconnectPairedSessionStoreError::InvalidTimestampOrder);
    }
    Ok((issued, expires))
}

pub(super) fn validate_originating_authority_lifetime(
    session: &RemoteEasyconnectPairedSessionRecord,
) -> Result<(), RemoteEasyconnectPairedSessionStoreError> {
    if session.originating_authority_expires_at_utc.is_none() {
        return if session.auth_provider == RemoteEasyconnectAuthProvider::Pistis {
            Err(
                RemoteEasyconnectPairedSessionStoreError::MissingOriginatingAuthorityExpiry {
                    session_id: session.session_id.clone(),
                },
            )
        } else {
            Ok(())
        };
    }
    ensure_renewal_within_originating_authority(session, &session.expires_at_utc)
}

pub(super) fn ensure_renewal_within_originating_authority(
    session: &RemoteEasyconnectPairedSessionRecord,
    requested_expires_at_utc: &str,
) -> Result<(), RemoteEasyconnectPairedSessionStoreError> {
    let requested_expiry = canonical_utc_seconds("expires_at_utc", requested_expires_at_utc)?;
    if let Some(originating_expiry) = session.originating_authority_expires_at_utc.as_deref() {
        let originating_expiry_seconds =
            canonical_utc_seconds("originating_authority_expires_at_utc", originating_expiry)?;
        if requested_expiry <= originating_expiry_seconds {
            return Ok(());
        }
        return Err(
            RemoteEasyconnectPairedSessionStoreError::OriginatingAuthorityExpiryExceeded {
                session_id: session.session_id.clone(),
                originating_authority_expires_at_utc: originating_expiry.to_string(),
            },
        );
    }
    Ok(())
}

pub(super) fn canonical_utc_seconds(
    field: &'static str,
    value: &str,
) -> Result<i64, RemoteEasyconnectPairedSessionStoreError> {
    dasobjectstore_core::utc::parse_canonical_utc_timestamp_seconds(value)
        .filter(|seconds| dasobjectstore_core::utc::format_utc_timestamp_seconds(*seconds) == value)
        .ok_or(RemoteEasyconnectPairedSessionStoreError::InvalidTimestamp { field })
}
