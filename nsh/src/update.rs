//! 更新清单、安装包下载、哈希校验与安装器升级。

use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};

use semver::Version;
use serde::Deserialize;
use sha2::{Digest, Sha256};

const MAX_PACKAGE_BYTES: u64 = 240 * 1024 * 1024;
pub const DEFAULT_ENDPOINT: &str =
    "https://github.com/Happier-X/fly-island/releases/latest/download/nsh-update.json";

#[derive(Debug, Clone, Deserialize)]
pub struct Manifest {
    pub version: String,
    pub url: String,
    pub sha256: String,
    #[serde(default)]
    pub signature: Option<String>,
    #[serde(default)]
    pub notes: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Available {
    pub version: String,
    pub url: String,
    pub sha256: String,
    pub signature: Option<String>,
    pub notes: Option<String>,
}

pub fn parse_manifest(bytes: &[u8], current: &str) -> Result<Option<Available>, String> {
    let manifest: Manifest =
        serde_json::from_slice(bytes).map_err(|error| format!("更新清单格式错误：{error}"))?;
    let next = Version::parse(manifest.version.trim())
        .map_err(|error| format!("更新版本号无效：{error}"))?;
    let running = Version::parse(current).map_err(|error| format!("当前版本号无效：{error}"))?;
    if next <= running {
        return Ok(None);
    }
    if manifest.url.trim().is_empty() {
        return Err("更新清单缺少 url。".to_string());
    }
    let hash = manifest.sha256.trim().to_ascii_lowercase();
    if hash.len() != 64 || !hash.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err("更新清单的 sha256 必须是 64 位十六进制。".to_string());
    }
    Ok(Some(Available {
        version: manifest.version,
        url: manifest.url,
        sha256: hash,
        signature: manifest.signature,
        notes: manifest.notes,
    }))
}

pub fn current_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

pub fn check(endpoint: &str) -> Result<Option<Available>, String> {
    let endpoint = if endpoint.trim().is_empty() { DEFAULT_ENDPOINT } else { endpoint };
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(12))
        .build()
        .map_err(|error| format!("创建更新请求失败：{error}"))?;
    let response = client
        .get(endpoint)
        .send()
        .map_err(|error| format!("检查更新失败：{error}"))?;
    if !response.status().is_success() {
        return Err(format!("检查更新失败：HTTP {}", response.status()));
    }
    let bytes = response
        .bytes()
        .map_err(|error| format!("读取更新清单失败：{error}"))?;
    parse_manifest(&bytes, current_version())
}

/// 下载安装包并校验 SHA-256。
pub fn download_installer(available: &Available, parent: &Path) -> Result<PathBuf, String> {
    let client = reqwest::blocking::Client::builder()
        .connect_timeout(Duration::from_secs(12))
        .timeout(Duration::from_secs(300))
        .build()
        .map_err(|error| format!("创建下载请求失败：{error}"))?;
    let response = client
        .get(&available.url)
        .send()
        .map_err(|error| format!("下载更新失败：{error}"))?;
    if !response.status().is_success() {
        return Err(format!("下载更新失败：HTTP {}", response.status()));
    }
    if response.content_length().is_some_and(|length| length > MAX_PACKAGE_BYTES) {
        return Err("更新包超过 240 MB，已拒绝。".to_string());
    }
    let bytes = response
        .bytes()
        .map_err(|error| format!("读取更新包失败：{error}"))?;
    if bytes.len() as u64 > MAX_PACKAGE_BYTES {
        return Err("更新包超过 240 MB，已拒绝。".to_string());
    }
    let actual = sha256_hex(&bytes);
    if actual != available.sha256 {
        return Err(format!(
            "SHA-256 不匹配：期望 {}，实际 {actual}",
            available.sha256
        ));
    }
    fs::create_dir_all(parent).map_err(|error| format!("创建更新临时目录失败：{error}"))?;
    let installer = parent.join(format!("FocuSD-Island-{}-setup.exe", available.version));
    fs::write(&installer, &bytes).map_err(|error| format!("写入安装包失败：{error}"))?;
    Ok(installer)
}

pub fn target_dir() -> Result<PathBuf, String> {
    if let Some(value) = std::env::var_os("NSH_UPDATE_TARGET_DIR") {
        return Ok(PathBuf::from(value));
    }
    std::env::current_exe()
        .map_err(|error| format!("找不到当前程序路径：{error}"))?
        .parent()
        .map(Path::to_path_buf)
        .ok_or_else(|| "找不到当前程序目录。".to_string())
}

/// 安装器等待当前进程退出，再原地升级并启动新版。
pub fn install_and_restart(installer: &Path, target: &Path) -> Result<(), String> {
    let mut command = Command::new(installer);
    command.args(["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/UPDATE=1"]);
    command.arg(format!("/UPDATEPID={}", std::process::id()));
    command.arg(format!("/DIR={}", target.display()));
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    std::os::windows::process::CommandExt::creation_flags(&mut command, CREATE_NO_WINDOW);
    command.spawn().map_err(|error| format!("启动更新安装器失败：{error}"))?;
    Ok(())
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect()
}

/// 设置页中的更新清单地址；空值使用官方地址。
pub fn normalize_endpoint(value: &str) -> String {
    value.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest(version: &str, hash: &str) -> String {
        format!(
            "{{\"version\":\"{version}\",\"url\":\"http://127.0.0.1/a.zip\",\"sha256\":\"{hash}\",\"notes\":\"n\"}}"
        )
    }

    #[test]
    fn sha256_is_lowercase_and_keeps_leading_zeroes() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            sha256_hex(b"hello"),
            "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824"
        );
    }

    #[test]
    fn newer_versions_need_a_valid_hash() {
        let hash = "a".repeat(64);
        let available = parse_manifest(manifest("9.9.9", &hash).as_bytes(), "0.1.0")
            .unwrap()
            .unwrap();
        assert_eq!(available.version, "9.9.9");
        assert!(parse_manifest(manifest("0.1.0", &hash).as_bytes(), "0.1.0").unwrap().is_none());
        assert!(parse_manifest(manifest("9.9.9", "bad").as_bytes(), "0.1.0").is_err());
    }

    fn serve_once(status: u16, body: &'static [u8]) -> String {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buffer = [0_u8; 2048];
            let _ = stream.read(&mut buffer);
            let reason = if status == 200 { "OK" } else { "Not Found" };
            let _ = write!(
                stream,
                "HTTP/1.1 {status} {reason}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            let _ = stream.write_all(body);
        });
        format!("http://{address}")
    }

    #[test]
    fn http_404_and_hash_mismatch_are_errors() {
        let base = serve_once(404, b"");
        let error = check(&format!("{base}/missing.json")).unwrap_err();
        assert!(error.contains("404"));

        let base = serve_once(200, b"not-a-zip");
        let available = Available {
            version: "0.1.2".to_string(),
            url: format!("{base}/pkg.zip"),
            sha256: "0".repeat(64),
            signature: None,
            notes: None,
        };
        let dir = std::env::temp_dir().join("focusd-update-hash-test");
        let error = download_installer(&available, &dir).unwrap_err();
        assert!(error.contains("SHA-256"));
    }

}
