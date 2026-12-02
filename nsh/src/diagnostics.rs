//! 宿主本地诊断与错误摘要补交。

use std::{
    fs::{self, OpenOptions},
    path::{Path, PathBuf},
    sync::Mutex,
    time::Duration,
};

const ENDPOINT: Option<&str> = option_env!("FOCUSD_DIAGNOSTICS_URL");
const DEFAULT_ENDPOINT: &str = "https://fly-island-reports.370125.xyz/report";
const STAGES: [&str; 5] = ["host_module", "host_window", "app_view", "message_loop", "panic"];
static QUEUE: Mutex<()> = Mutex::new(());

pub fn configured() -> bool {
    cfg!(feature = "embedded") && endpoint().is_some()
}

fn endpoint() -> Option<reqwest::Url> {
    let url = reqwest::Url::parse(ENDPOINT.unwrap_or(DEFAULT_ENDPOINT)).ok()?;
    (url.scheme() == "https").then_some(url)
}

fn directory() -> Option<PathBuf> {
    Some(PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
        .join("灵动岛")
        .join("diagnostics"))
}

fn opted_in() -> bool {
    let Some(appdata) = std::env::var_os("APPDATA") else {
        return false;
    };
    let settings = PathBuf::from(appdata).join("com.focusd.island.nsh").join("settings.json");
    fs::read(settings)
        .ok()
        .and_then(|raw| serde_json::from_slice::<serde_json::Value>(&raw).ok())
        .and_then(|settings| settings["auto_error_reports"].as_bool())
        .unwrap_or(false)
}

pub fn start() {
    let mut logger = env_logger::Builder::from_env(env_logger::Env::default().default_filter_or(
        "warn,focusd_island_host=info,nsh_app_focusd_island_nsh::diagnostics=info",
    ));
    let dir = directory();
    if let Some(dir) = &dir {
        let path = dir.join("host.log");
        if fs::create_dir_all(&dir).is_ok()
            && let Ok(file) = OpenOptions::new().create(true).append(true).open(&path)
        {
            if file.metadata().is_ok_and(|meta| meta.len() >= 1_048_576) {
                let _ = file.set_len(0);
            }
            logger.target(env_logger::Target::Pipe(Box::new(file)));
        }
    }
    logger.init();
    log::info!("灵动岛 {}", crate::update::current_version());
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic| {
        error("panic", None, panic);
        previous(panic);
    }));
    if let (Some(dir), Some(url)) = (dir, endpoint().filter(|_| opted_in())) {
        std::thread::spawn(move || submit(&dir, url));
    }
}

pub fn error(stage: &'static str, code: Option<i32>, detail: &dyn std::fmt::Display) {
    log::error!("{stage}: {detail}");
    if !configured() || !opted_in() {
        return;
    }
    let (Some(dir), Ok(_queue)) = (directory(), QUEUE.lock()) else {
        return;
    };
    let report = serde_json::json!({
        "version": crate::update::current_version(),
        "stage": stage,
        "code": code,
    });
    if let Err(error) = fs::write(dir.join(format!("{stage}.json")), report.to_string()) {
        log::warn!("保存错误摘要失败: {error}");
    }
}

fn submit(dir: &Path, url: reqwest::Url) {
    let Ok(client) = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(25))
        .redirect(reqwest::redirect::Policy::none())
        .build()
    else {
        return;
    };
    for stage in STAGES {
        if !opted_in() {
            break;
        }
        let path = dir.join(format!("{stage}.json"));
        let Ok(raw) = fs::read(&path) else {
            continue;
        };
        let Ok(report) = serde_json::from_slice::<serde_json::Value>(&raw) else {
            continue;
        };
        let response = client.post(url.clone()).json(&serde_json::json!({
            "version": report["version"],
            "stage": stage,
            "code": report["code"],
        })).send();
        let status = match response {
            Ok(response) if response.status().is_success() => response.status(),
            Ok(response) => {
                log::warn!("错误摘要提交未获确认 ({stage}): HTTP {}", response.status());
                break;
            }
            Err(error) => {
                log::warn!("错误摘要提交未获确认 ({stage}): {}", error.without_url());
                break;
            }
        };
        if let Ok(_queue) = QUEUE.lock()
            && fs::read(&path).is_ok_and(|current| current == raw)
        {
            match fs::remove_file(path) {
                Ok(()) => log::info!("错误摘要已确认并清除 ({stage}): HTTP {status}"),
                Err(error) => log::warn!("错误摘要收到 HTTP {status}，但清除失败 ({stage}): {error}"),
            }
        }
    }
}
