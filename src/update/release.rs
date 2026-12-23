//! The newest release on GitHub: its version and where its exe and signature are.

use std::time::Duration;

use super::version::Version;

const LATEST: &str = "https://api.github.com/repos/awhare-club/pulse/releases/latest";

pub struct Latest {
    pub version: Version,
    pub exe_url: String,
    pub signature_url: String,
}

pub fn latest() -> Result<Latest, String> {
    let body = super::download::agent(Duration::from_secs(4))
        .get(LATEST)
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(|_| "offline or GitHub did not answer".to_string())?
        .body_mut()
        .read_to_string()
        .map_err(|_| "GitHub's answer was cut short".to_string())?;
    parse(&body)
}

fn parse(body: &str) -> Result<Latest, String> {
    let json: serde_json::Value = serde_json::from_str(body).map_err(|_| "GitHub's answer was not JSON")?;
    let version = json["tag_name"].as_str().and_then(Version::parse).ok_or("the newest release has no version")?;
    let asset = |name: &str| {
        json["assets"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|asset| asset["name"] == name)
            .and_then(|asset| asset["browser_download_url"].as_str())
            .map(str::to_owned)
            .ok_or_else(|| format!("release {version} has no {name}"))
    };
    Ok(Latest { version, exe_url: asset("pulse.exe")?, signature_url: asset("pulse.exe.sig")? })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_release() {
        let body = r#"{"tag_name":"v0.3.1","assets":[
            {"name":"pulse.exe","browser_download_url":"https://x/pulse.exe"},
            {"name":"pulse.exe.sig","browser_download_url":"https://x/pulse.exe.sig"}]}"#;
        let latest = parse(body).unwrap();
        assert_eq!(latest.version.to_string(), "0.3.1");
        assert_eq!(latest.signature_url, "https://x/pulse.exe.sig");
    }

    #[test]
    fn refuses_a_release_without_a_signature() {
        let body = r#"{"tag_name":"v0.3.1","assets":[{"name":"pulse.exe","browser_download_url":"https://x"}]}"#;
        assert!(parse(body).is_err_and(|e| e.contains("pulse.exe.sig")));
    }
}
