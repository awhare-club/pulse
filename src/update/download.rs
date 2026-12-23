//! HTTPS downloads with a time limit and a size limit.

use std::io::Read;
use std::time::Duration;

use ureq::Agent;

/// Far above pulse's size; anything bigger is not pulse.
const EXE_LIMIT: usize = 32 << 20;
const SIGNATURE_LIMIT: u64 = 1024;

pub fn agent(timeout: Duration) -> Agent {
    Agent::config_builder().timeout_global(Some(timeout)).user_agent("awhare-pulse").build().into()
}

pub fn small(url: &str) -> Result<Vec<u8>, String> {
    agent(Duration::from_secs(5))
        .get(url)
        .call()
        .map_err(|_| "could not download the signature".to_string())?
        .body_mut()
        .with_config()
        .limit(SIGNATURE_LIMIT)
        .read_to_vec()
        .map_err(|_| "could not download the signature".to_string())
}

pub fn exe(url: &str, mut progress: impl FnMut(f64)) -> Result<Vec<u8>, String> {
    let fail = |_| "the download stopped".to_string();
    let mut response = agent(Duration::from_secs(60)).get(url).call().map_err(fail)?;
    let total = response.body().content_length().unwrap_or(0) as usize;
    if total > EXE_LIMIT {
        return Err("the download is too big to be pulse".into());
    }
    let mut reader = response.body_mut().with_config().limit(EXE_LIMIT as u64).reader();
    let mut bytes = Vec::with_capacity(total);
    let mut chunk = [0u8; 64 * 1024];
    loop {
        let read = reader.read(&mut chunk).map_err(|_| "the download stopped".to_string())?;
        if read == 0 {
            break;
        }
        bytes.extend_from_slice(&chunk[..read]);
        if total > 0 {
            progress(bytes.len() as f64 / total as f64);
        }
    }
    Ok(bytes)
}
