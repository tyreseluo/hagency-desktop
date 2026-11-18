//! In-memory account proof only: never a grant or an execution reservation.
use std::sync::Mutex;
use std::time::{Duration, Instant};
mod recovery;

// Proof TTL is bounded at 30 s independently of token expiry; token validity
// remains with the SDK/server; terminal auth errors invalidate immediately.
const PROOF_TTL: Duration = Duration::from_secs(30);
pub(super) const UNAVAILABLE: &str = "matrix_authorization_unavailable";
pub(super) const REQUIRED: &str = "matrix_authorization_required";

#[derive(Clone, PartialEq, Eq)]
pub(super) struct Key {
    pub epoch: u64,
    pub revision: u64,
    pub origin: String,
    pub issuer: String,
    pub owner: String,
    pub device: String,
    pub client: String,
    // No Debug/Serialize: opaque token identity stays in memory only.
    pub token: [u8; 32],
}
#[derive(Default)]
struct State {
    key: Option<Key>,
    until: Option<Instant>,
    error: Option<(&'static str, Instant)>,
    fence: u64,
    attempts: u64,
}
#[derive(Default)]
pub(super) struct Cache {
    gate: tokio::sync::Mutex<()>,
    state: Mutex<State>,
}
impl Cache {
    fn fence(&self) -> u64 { self.state.lock().unwrap_or_else(|e| e.into_inner()).fence }
    fn check_fence(&self, fence: u64) -> Result<(), &'static str> {
        let state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if state.fence != fence {
            return Err(if state.error.is_some_and(|(error, _)| error == REQUIRED) { REQUIRED } else { UNAVAILABLE });
        }
        Ok(())
    }
    pub fn expire(&self) {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        state.fence = state.fence.wrapping_add(1);
        state.until = None;
        state.error = None;
    }
    pub fn invalidate(&self) {
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        state.fence = state.fence.wrapping_add(1);
        state.until = None;
        // A new token key may recover; this exact rejected token may not reuse
        // an earlier proof or silently reauthorize after a server 401.
        state.error = Some((REQUIRED, Instant::now()));
    }
    pub async fn prove<F, Fut>(&self, key: Key, fresh: bool, check: impl Fn() -> Result<(), &'static str>, probe: F) -> Result<(), &'static str>
    where F: FnOnce() -> Fut, Fut: std::future::Future<Output = Result<(), &'static str>> {
        check()?;
        let ticket = self.state.lock().unwrap_or_else(|e| e.into_inner()).attempts;
        let _gate = self.gate.lock().await;
        check()?;
        let fence = {
            let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
            if state.key.as_ref() != Some(&key) {
                state.key = Some(key);
                state.until = None;
                state.error = None;
            }
            if let Some((error, retry_at)) = state.error {
                if error != UNAVAILABLE || retry_at > Instant::now() { return Err(error); }
            }
            if state.until.is_some_and(|until| until > Instant::now()) && (!fresh || state.attempts > ticket) { return Ok(()); }
            state.until = None;
            state.fence
        };
        let result = probe().await;
        check()?;
        let mut state = self.state.lock().unwrap_or_else(|e| e.into_inner());
        if state.fence != fence { return Err(REQUIRED); }
        state.attempts = state.attempts.wrapping_add(1);
        match result {
            Ok(()) => { state.until = Some(Instant::now() + PROOF_TTL); state.error = None; }
            Err(error) => {
                let jitter = u64::from(uuid::Uuid::new_v4().as_bytes()[0]);
                state.error = Some((error, Instant::now() + Duration::from_millis(500 + jitter)));
            }
        }
        result
    }
}

fn validate_identity(owner: &str, device: Option<&str>, key: &Key) -> Result<(), &'static str> {
    if owner != key.owner || device != Some(key.device.as_str()) { return Err("matrix_account_mismatch"); }
    Ok(())
}

impl super::Service {
    fn proof_key(&self, client: &matrix_sdk::Client) -> Result<Key, &'static str> {
        self.check().map_err(|_| "matrix_account_changed")?;
        if client.homeserver().as_str() != self.0.origin || client.user_id().is_none_or(|u| u.as_str() != self.0.owner) { return Err("matrix_account_changed"); }
        Ok(Key {
            epoch: self.0.epoch, revision: self.0.client_revision,
            origin: self.0.origin.clone(), issuer: format!("{}auth/", self.0.origin), owner: self.0.owner.clone(),
            device: client.device_id().ok_or(REQUIRED)?.to_string(),
            client: client.oauth().client_id().ok_or("matrix_oauth_sign_in_required")?.to_string(),
            token: *blake3::hash(client.access_token().ok_or(REQUIRED)?.as_bytes()).as_bytes(),
        })
    }
    pub(super) async fn prove_matrix(&self, fresh: bool) -> Result<super::MatrixAccessToken, &'static str> {
        self.check().map_err(|_| "matrix_account_changed")?;
        let client = crate::sliding_sync::get_client().ok_or("matrix_account_changed")?;
        let key = self.proof_key(&client)?;
        let fence = self.0.matrix_proof.fence();
        let check = || {
            let current = self.proof_key(&client)?;
            self.0.matrix_proof.check_fence(fence)?;
            if current != key {
                let mut rotated = key.clone(); rotated.token = current.token;
                return Err(if rotated == current { UNAVAILABLE } else { "matrix_account_changed" });
            }
            Ok(())
        };
        self.0.matrix_proof.prove(key.clone(), fresh, check, || recovery::recover(&check, || async {
            // One aggregate budget covers cold discovery and typed SDK whoami.
            // The SDK owns warm metadata caching and OAuth refresh; disable this
            // request's inner retry loop so the bounded helper is the only one.
            let metadata = client.oauth().cached_server_metadata().await.map_err(recovery::discovery_error)?;
            check()?;
            if metadata.issuer.as_str() != key.issuer { return Err("unsupported_hagency_issuer"); }
            let identity = client.send(matrix_sdk::ruma::api::client::account::whoami::v3::Request::new())
                .with_request_config(matrix_sdk::config::RequestConfig::new().disable_retry())
                .await.map_err(|e| recovery::http_error(&e))?;
            check()?;
            validate_identity(identity.user_id.as_str(), identity.device_id.as_ref().map(|d| d.as_str()), &key)
        })).await?;
        let access_token = client.access_token().ok_or(REQUIRED)?;
        check()?;
        if blake3::hash(access_token.as_bytes()).as_bytes() != &key.token { return Err(UNAVAILABLE); }
        Ok(super::MatrixAccessToken { access_token, client_id: key.client })
    }
}

#[cfg(test)]
mod tests;
