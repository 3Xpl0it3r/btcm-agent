use std::time::{SystemTime, UNIX_EPOCH};

const CHARSET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
const DEFAULT_RANDONM_ID_LEN: usize = 12;

pub(crate) fn random_id(prefix: impl Into<String>) -> String {
    let mut state = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos() as u64
        | 1;

    let mut out = prefix.into();
    out.push('-');
    out.reserve(DEFAULT_RANDONM_ID_LEN);
    for _ in 0..DEFAULT_RANDONM_ID_LEN {
        state ^= state >> 12;
        state ^= state << 25;
        state ^= state >> 27;
        out.push(CHARSET[(state % CHARSET.len() as u64) as usize] as char);
    }
    out
}
