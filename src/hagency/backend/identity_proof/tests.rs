use super::*;
use std::sync::{Arc, atomic::{AtomicBool, AtomicUsize, Ordering}};

pub(super) fn key() -> Key {
    Key { epoch: 1, revision: 1, origin: "https://fixture.invalid/".into(), issuer: "https://fixture.invalid/auth/".into(), owner: "@fixture:invalid".into(), device: "fixture-device".into(), client: "fixture-client".into(), token: [1; 32] }
}

#[tokio::test]
async fn concurrent_management_reads_share_one_proof_and_fresh_callers_coalesce() {
    let cache = Arc::new(Cache::default());
    let calls = Arc::new(AtomicUsize::new(0));
    let mut tasks = Vec::new();
    for _ in 0..24 {
        let cache = cache.clone(); let calls = calls.clone();
        tasks.push(tokio::spawn(async move {
            cache.prove(key(), false, || Ok(()), || async {
                calls.fetch_add(1, Ordering::SeqCst);
                tokio::time::sleep(Duration::from_millis(20)).await;
                Ok(())
            }).await
        }));
    }
    for task in tasks { assert_eq!(task.await.unwrap(), Ok(())); }
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    cache.prove(key(), true, || Ok(()), || async { calls.fetch_add(1, Ordering::SeqCst); Ok(()) }).await.unwrap();
    assert_eq!(calls.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn every_identity_dimension_and_token_rotation_force_a_new_proof() {
    let cache = Cache::default(); let calls = AtomicUsize::new(0);
    let mut keys = vec![key()];
    for index in 0..8 {
        let mut k = key();
        match index { 0 => k.epoch += 1, 1 => k.revision += 1, 2 => k.origin.push('x'), 3 => k.issuer.push('x'), 4 => k.owner.push('x'), 5 => k.device.push('x'), 6 => k.client.push('x'), _ => k.token = [2; 32] }
        keys.push(k);
    }
    for k in keys {
        cache.prove(k, false, || Ok(()), || async { calls.fetch_add(1, Ordering::SeqCst); Ok(()) }).await.unwrap();
    }
    assert_eq!(calls.load(Ordering::SeqCst), 9);
}

#[tokio::test]
async fn account_switch_while_awaiting_whoami_cannot_publish_old_proof() {
    let cache = Cache::default(); let live = AtomicBool::new(true);
    let result = cache.prove(key(), false, || if live.load(Ordering::SeqCst) { Ok(()) } else { Err("matrix_account_changed") }, || async {
        cache.invalidate(); live.store(false, Ordering::SeqCst); Ok(())
    }).await;
    assert_eq!(result, Err("matrix_account_changed"));
    assert!(cache.state.lock().unwrap().until.is_none());
}

#[tokio::test]
async fn eof_stays_unavailable_and_cooldown_prevents_a_tight_loop() {
    let cache = Cache::default(); let calls = AtomicUsize::new(0);
    for _ in 0..100 {
        assert_eq!(cache.prove(key(), false, || Ok(()), || async { calls.fetch_add(1, Ordering::SeqCst); Err(UNAVAILABLE) }).await, Err(UNAVAILABLE));
    }
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert!(cache.state.lock().unwrap().until.is_none());
}

#[tokio::test]
async fn terminal_error_requires_login_and_never_reuses_a_good_proof() {
    let cache = Cache::default();
    cache.prove(key(), false, || Ok(()), || async { Ok(()) }).await.unwrap();
    cache.invalidate();
    assert_eq!(cache.prove(key(), false, || Ok(()), || async { panic!("rejected token must not be reproved") }).await, Err(REQUIRED));
    let mut rotated = key(); rotated.token = [3; 32];
    cache.prove(rotated, false, || Ok(()), || async { Ok(()) }).await.unwrap();
}

#[tokio::test]
async fn invalidation_during_inflight_probe_fences_its_late_success() {
    let cache = Cache::default();
    assert_eq!(cache.prove(key(), false, || Ok(()), || async { cache.invalidate(); Ok(()) }).await, Err(REQUIRED));
    assert!(cache.state.lock().unwrap().until.is_none());
}

#[tokio::test]
async fn ttl_is_thirty_seconds_and_expired_proof_must_be_replaced() {
    assert_eq!(PROOF_TTL, Duration::from_secs(30));
    let cache = Cache::default();
    cache.prove(key(), false, || Ok(()), || async { Ok(()) }).await.unwrap();
    cache.state.lock().unwrap().until = Some(Instant::now() - Duration::from_millis(1));
    assert_eq!(cache.prove(key(), false, || Ok(()), || async { Err(REQUIRED) }).await, Err(REQUIRED));
}

#[tokio::test]
async fn explicit_refresh_invalidates_even_if_sdk_keeps_the_same_token() {
    let cache = Cache::default();
    cache.prove(key(), false, || Ok(()), || async { Ok(()) }).await.unwrap();
    cache.expire();
    assert_eq!(cache.prove(key(), false, || Ok(()), || async { Err(UNAVAILABLE) }).await, Err(UNAVAILABLE));
}

#[test]
fn both_owner_and_device_must_match_in_the_shared_proof_path() {
    let key = key();
    assert_eq!(validate_identity(&key.owner, Some(&key.device), &key), Ok(()));
    assert_eq!(validate_identity("@other:invalid", Some(&key.device), &key), Err("matrix_account_mismatch"));
    assert_eq!(validate_identity(&key.owner, Some("other-device"), &key), Err("matrix_account_mismatch"));
    assert_eq!(validate_identity(&key.owner, None, &key), Err("matrix_account_mismatch"));
}
