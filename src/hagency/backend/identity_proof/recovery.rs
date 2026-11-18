//! One retry loop for a due proof, never for a management mutation.
use super::*;

const PROOF_BUDGET: Duration = Duration::from_secs(8);

async fn guarded<F>(future: F, deadline: tokio::time::Instant, check: &impl Fn() -> Result<(), &'static str>) -> Result<(), &'static str>
where F: std::future::Future<Output = Result<(), &'static str>> {
    check()?;
    tokio::select! {
        biased;
        _ = tokio::time::sleep_until(deadline) => Err(UNAVAILABLE),
        result = async {
            loop {
                tokio::time::sleep(Duration::from_millis(25)).await;
                if let Err(error) = check() { break Err::<(), &'static str>(error); }
            }
        } => result,
        result = future => { check()?; result }
    }
}

pub(super) async fn recover<F, Fut>(check: &impl Fn() -> Result<(), &'static str>, attempt: F) -> Result<(), &'static str>
where F: FnMut() -> Fut, Fut: std::future::Future<Output = Result<(), &'static str>> {
    recover_until(tokio::time::Instant::now() + PROOF_BUDGET, check, attempt).await
}
async fn recover_until<F, Fut>(deadline: tokio::time::Instant, check: &impl Fn() -> Result<(), &'static str>, mut attempt: F) -> Result<(), &'static str>
where F: FnMut() -> Fut, Fut: std::future::Future<Output = Result<(), &'static str>> {
    for number in 0..3 {
        check()?;
        match guarded(attempt(), deadline, check).await {
            Ok(()) => return Ok(()),
            Err(error) if error != UNAVAILABLE => return Err(error),
            Err(_) => {}
        }
        check()?;
        if number == 2 || tokio::time::Instant::now() >= deadline { return Err(UNAVAILABLE); }
        let jitter = u64::from(uuid::Uuid::new_v4().as_bytes()[0]);
        let delay = Duration::from_millis((500 << number) + jitter);
        guarded(async { tokio::time::sleep(delay).await; Ok(()) }, deadline, check).await?;
    }
    Err(UNAVAILABLE)
}

pub(super) fn http_error(error: &matrix_sdk::HttpError) -> &'static str {
    if let matrix_sdk::HttpError::Cached(error) = error { return http_error(error); }
    if crate::session_auth::http_requires_login(error) { return REQUIRED; }
    if matches!(error, matrix_sdk::HttpError::RefreshToken(_)) { return UNAVAILABLE; }
    if matches!(error, matrix_sdk::HttpError::Reqwest(_)) || error.as_client_api_error().is_some_and(|e| e.status_code.as_u16() == 429 || e.status_code.as_u16() >= 500) { return UNAVAILABLE; }
    "invalid_hagency_metadata"
}
pub(super) fn discovery_error(error: matrix_sdk::authentication::oauth::error::OAuthDiscoveryError) -> &'static str {
    use matrix_sdk::authentication::oauth::error::{OAuthDiscoveryError, RequestTokenError, BasicErrorResponseType};
    match error {
        OAuthDiscoveryError::Http(error) => http_error(&error),
        OAuthDiscoveryError::Oidc(RequestTokenError::Request(_)) => UNAVAILABLE,
        OAuthDiscoveryError::Oidc(RequestTokenError::ServerResponse(response)) => match response.error() {
            error if matches!(error.as_ref(), "server_error" | "temporarily_unavailable") => UNAVAILABLE,
            BasicErrorResponseType::InvalidClient | BasicErrorResponseType::InvalidGrant | BasicErrorResponseType::UnauthorizedClient => REQUIRED,
            _ => "invalid_hagency_metadata",
        },
        _ => "invalid_hagency_metadata",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, atomic::{AtomicBool, AtomicUsize, Ordering}};

    #[tokio::test]
    async fn one_failed_transport_recovers_and_concurrent_readers_share_the_attempts() {
        let cache = Arc::new(Cache::default()); let calls = Arc::new(AtomicUsize::new(0));
        let mut tasks = Vec::new();
        for _ in 0..20 {
            let cache = cache.clone(); let calls = calls.clone();
            tasks.push(tokio::spawn(async move {
                cache.prove(super::super::tests::key(), false, || Ok(()), || async { recover(&|| Ok(()), || async {
                    if calls.fetch_add(1, Ordering::SeqCst) == 0 { Err(UNAVAILABLE) } else { Ok(()) }
                }).await }).await
            }));
        }
        for task in tasks { assert_eq!(task.await.unwrap(), Ok(())); }
        assert_eq!(calls.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn persistent_transport_failure_stops_at_the_single_deadline() {
        let calls = AtomicUsize::new(0); let start = tokio::time::Instant::now();
        let result = recover_until(start + Duration::from_millis(60), &|| Ok(()), || async {
            calls.fetch_add(1, Ordering::SeqCst); std::future::pending::<Result<(), &'static str>>().await
        }).await;
        assert_eq!(result, Err(UNAVAILABLE));
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert!(start.elapsed() < Duration::from_secs(1));
    }

    #[tokio::test]
    async fn persistent_failure_never_exceeds_three_attempts() {
        let calls = AtomicUsize::new(0);
        assert_eq!(recover(&|| Ok(()), || async { calls.fetch_add(1, Ordering::SeqCst); Err(UNAVAILABLE) }).await, Err(UNAVAILABLE));
        assert_eq!(calls.load(Ordering::SeqCst), 3);
    }

    #[tokio::test]
    async fn cold_metadata_and_whoami_share_budget_and_warm_metadata_stays_cached() {
        let metadata = AtomicUsize::new(0); let ready = AtomicBool::new(false); let whoami = AtomicUsize::new(0);
        recover(&|| Ok(()), || async {
            if !ready.load(Ordering::SeqCst) {
                if metadata.fetch_add(1, Ordering::SeqCst) == 0 { return Err(UNAVAILABLE); }
                ready.store(true, Ordering::SeqCst);
            }
            if whoami.fetch_add(1, Ordering::SeqCst) == 0 { Err(UNAVAILABLE) } else { Ok(()) }
        }).await.unwrap();
        assert_eq!(metadata.load(Ordering::SeqCst), 2);
        assert_eq!(whoami.load(Ordering::SeqCst), 2);
        for terminal in [REQUIRED, "unsupported_hagency_issuer", "matrix_account_mismatch", "invalid_hagency_metadata"] {
            let calls = AtomicUsize::new(0);
            assert_eq!(recover(&|| Ok(()), || async { calls.fetch_add(1, Ordering::SeqCst); Err(terminal) }).await, Err(terminal));
            assert_eq!(calls.load(Ordering::SeqCst), 1);
        }
    }

    #[tokio::test]
    async fn account_logout_and_token_rotation_during_backoff_cancel_old_work() {
        for error in ["matrix_account_changed", REQUIRED, UNAVAILABLE] {
            let changed = AtomicBool::new(false); let calls = AtomicUsize::new(0);
            let check = || if changed.load(Ordering::SeqCst) { Err(error) } else { Ok(()) };
            let proof = recover(&check, || async { calls.fetch_add(1, Ordering::SeqCst); Err(UNAVAILABLE) });
            let change = async { tokio::time::sleep(Duration::from_millis(70)).await; changed.store(true, Ordering::SeqCst); };
            let (result, ()) = tokio::join!(proof, change);
            assert_eq!(result, Err(error));
            assert_eq!(calls.load(Ordering::SeqCst), 1);
        }
    }

    #[tokio::test]
    async fn terminal_management_rejection_cancels_an_inflight_retry_delay() {
        let cache = Cache::default(); let fence = cache.fence(); let calls = AtomicUsize::new(0);
        let check = || cache.check_fence(fence);
        let proof = cache.prove(super::super::tests::key(), false, check, || recover(&check, || async {
            calls.fetch_add(1, Ordering::SeqCst); Err(UNAVAILABLE)
        }));
        let rejection = async { tokio::time::sleep(Duration::from_millis(70)).await; cache.invalidate(); };
        let (result, ()) = tokio::join!(proof, rejection);
        assert_eq!(result, Err(REQUIRED));
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn typed_sdk_sync_and_proof_independently_recover_after_fixture_eof() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let origin = format!("http://{}/", listener.local_addr().unwrap());
        let whoami = Arc::new(AtomicUsize::new(0)); let sync = Arc::new(AtomicUsize::new(0));
        let whoami_count = whoami.clone(); let sync_count = sync.clone();
        let server = tokio::spawn(async move {
            loop {
                let (mut stream, _) = listener.accept().await.unwrap();
                let whoami = whoami_count.clone(); let sync = sync_count.clone();
                tokio::spawn(async move {
                    let mut bytes = Vec::new(); let mut chunk = [0u8; 1024];
                    while !bytes.windows(4).any(|part| part == b"\r\n\r\n") {
                        let count = stream.read(&mut chunk).await.unwrap_or(0);
                        if count == 0 { return; }
                        bytes.extend_from_slice(&chunk[..count]);
                        assert!(bytes.len() < 16384);
                    }
                    let is_whoami = bytes.windows(6).any(|part| part == b"whoami");
                    let is_sync = bytes.windows(5).any(|part| part == b"/sync");
                    let body = if is_whoami {
                        if whoami.fetch_add(1, Ordering::SeqCst) == 0 { return; }
                        r#"{"user_id":"@fixture:test","device_id":"fixture"}"#
                    } else if is_sync {
                        if sync.fetch_add(1, Ordering::SeqCst) == 0 { return; }
                        r#"{"next_batch":"fixture-batch","rooms":{}}"#
                    } else { r#"{"versions":["v1.16"],"unstable_features":{}}"# };
                    stream.write_all(format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).as_bytes()).await.unwrap();
                });
            }
        });
        // A completely separate in-memory SDK client: no saved session, global
        // account, owner credential or live server. The session is fabricated.
        let client = matrix_sdk::Client::builder().homeserver_url(origin)
            .with_encryption_settings(matrix_sdk::encryption::EncryptionSettings {
                auto_enable_cross_signing: false, auto_enable_backups: false,
                backup_download_strategy: matrix_sdk::encryption::BackupDownloadStrategy::OneShot,
            }).build().await.unwrap();
        let session = serde_json::from_value(serde_json::json!({"user_id":"@fixture:test","device_id":"fixture","access_token":"fixture-only","refresh_token":null})).unwrap();
        client.matrix_auth().restore_session(session, Default::default()).await.unwrap();
        let cache = Cache::default(); let check = || Ok(());
        let proof = cache.prove(super::super::tests::key(), false, check, || recover(&check, || async {
            client.send(matrix_sdk::ruma::api::client::account::whoami::v3::Request::new())
                .with_request_config(matrix_sdk::config::RequestConfig::new().disable_retry())
                .await.map_err(|e| http_error(&e))?;
            Ok(())
        }));
        let syncing = client.send(matrix_sdk::ruma::api::client::sync::sync_events::v3::Request::new())
            .with_request_config(matrix_sdk::config::RequestConfig::new().retry_limit(3));
        let (proof, syncing) = tokio::join!(proof, syncing);
        assert_eq!(proof, Ok(())); assert!(syncing.is_ok());
        assert_eq!(whoami.load(Ordering::SeqCst), 2);
        assert_eq!(sync.load(Ordering::SeqCst), 2);
        cache.prove(super::super::tests::key(), false, check, || async { panic!("cached proof must not make another request") }).await.unwrap();
        server.abort();
    }
}
