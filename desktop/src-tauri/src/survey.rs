//! Dedicated, first-party offline shell. The WebView has one typed bridge,
//! no workstation IPC, chooser paths, identity selection or external content.
mod consent;
mod profile;
#[cfg(test)]
mod tests;

use std::sync::{Arc, Mutex, MutexGuard};

use base64::{Engine, engine::general_purpose::STANDARD};
use llmos_survey_host::{
    Grant, Result, Runner,
    documents::{self, Format, Request},
    runtime::Installed,
};
use serde::Deserialize;
use serde_json::{Value, json};
use tauri::{Manager, WebviewWindow, WebviewWindowBuilder, WindowEvent};

use crate::trusted_ui::sha256_bytes;
use consent::{Gate, Moment, Source};
use profile::{Paths, Profile};

const UNAVAILABLE: &str = "unavailable";
const INVALID: &str = "invalid_input";
const ID: &str = "io.github.cty12356541.llmos-survey";

fn random() -> Result<[u8; 32]> {
    let mut bytes = [0; 32];
    getrandom::fill(&mut bytes).map_err(|_| UNAVAILABLE)?;
    Ok(bytes)
}

#[derive(Deserialize)]
#[serde(
    tag = "op",
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
enum Control {
    Status {},
    Prepare {},
    Decide {
        challenge: String,
        allow: bool,
        source: Option<Source>,
    },
    Revoke {},
    DigestPng {
        png_base64: String,
    },
    ShowExport {},
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Action {
    Control(Control),
    Document(Request),
}

struct Call {
    action: Action,
    session: Option<String>,
}

impl Call {
    fn parse(mut value: Value) -> Result<Self> {
        let session = value.as_object_mut().ok_or(INVALID)?.remove("session");
        let action: Action = serde_json::from_value(value).map_err(|_| INVALID)?;
        let public = matches!(
            action,
            Action::Control(Control::Status {} | Control::Prepare {} | Control::Decide { .. })
        );
        match (public, session) {
            (true, None) => Ok(Self {
                action,
                session: None,
            }),
            (false, Some(Value::String(s))) if s.len() == 64 => Ok(Self {
                action,
                session: Some(s),
            }),
            (false, _) => Err("unauthorized"),
            _ => Err(INVALID),
        }
    }
}

struct Host {
    profile: Profile,
    worker: Installed,
    gate: Mutex<Gate>,
}

struct Access<'a> {
    host: &'a Host,
    page: u64,
    token: &'a str,
}

impl Grant for Access<'_> {
    fn check(&self) -> Result<()> {
        self.publish(|| Ok(()))
    }

    fn publish<T>(&self, write: impl FnOnce() -> Result<T>) -> Result<T> {
        // Check authorization before inspecting the database identity.
        // Release the gate during the account lock wait, then reject a
        // revocation or expiry that happened while verifying the binding.
        self.host.session(self.page)?.check(self.token)?;
        self.host.profile.verify_access()?;
        // The same mutex fences publication, page destruction and revoke.
        // Worker execution and report reads never hold this lock.
        let mut gate = self.host.session(self.page)?;
        gate.check(self.token)?;
        write()
    }
}

impl Host {
    fn open(paths: Paths, pin: &str) -> Result<Self> {
        let (profile, worker, desktop) = Profile::open(paths, pin)?;
        Ok(Self {
            profile,
            worker,
            gate: Mutex::new(Gate::new(desktop)),
        })
    }

    fn lock(&self) -> Result<MutexGuard<'_, Gate>> {
        self.gate.lock().map_err(|_| UNAVAILABLE)
    }

    fn session(&self, page: u64) -> Result<MutexGuard<'_, Gate>> {
        let gate = self.lock()?;
        gate.page(page)?;
        Ok(gate)
    }

    fn identity(&self) -> Result<Value> {
        let mut value = serde_json::to_value(self.worker.identity()).map_err(|_| UNAVAILABLE)?;
        value["manifestDigest"] = Value::String(self.worker.manifest_digest_hex());
        Ok(value)
    }

    fn request(&self, call: Call, page: u64, arrival: Moment) -> Result<Value> {
        if let Some(token) = call.session {
            if matches!(call.action, Action::Control(Control::Revoke {})) {
                // Revocation must work even when installation files go missing.
                return self.session(page)?.revoke(&token);
            }
            let grant = Access {
                host: self,
                page,
                token: &token,
            };
            grant.check()?;
            self.worker.recheck()?;
            grant.check()?;
            let response = match call.action {
                Action::Control(Control::DigestPng { png_base64 }) => digest_png(&png_base64),
                Action::Control(Control::ShowExport {}) => grant.publish(|| {
                    self.profile.reveal()?;
                    Ok(json!({}))
                }),
                Action::Document(request) => {
                    let export = match &request {
                        Request::Export {
                            report_id,
                            expected_revision,
                            format,
                            ..
                        } => Some((
                            report_id.clone(),
                            *expected_revision,
                            match format {
                                Format::Html => "html",
                                Format::Json => "json",
                            },
                        )),
                        _ => None,
                    };
                    let root = grant.publish(|| self.profile.reports())?;
                    let outcome = documents::dispatch(&root, &self.worker, &grant, request)?;
                    // dispatch verified the report ID, business revision and digest against the head.
                    match (export, outcome.export) {
                        (None, None) => Ok(outcome.response),
                        (Some((id, revision, ext)), Some(bytes)) => grant.publish(|| {
                            let name = self.profile.export(&bytes, &id, revision, ext)?;
                            Ok(json!({"fileName":name}))
                        }),
                        _ => Err(UNAVAILABLE),
                    }
                }
                _ => Err(INVALID),
            };
            grant.check()?;
            return response;
        }
        self.profile.verify()?;
        self.worker.recheck()?;
        let identity = self.identity()?;
        let mut gate = self.session(page)?;
        match call.action {
            Action::Control(Control::Status {}) => Ok(gate.status(identity)),
            Action::Control(Control::Prepare {}) => gate.prepare(
                self.worker.identity(),
                &self.worker.manifest_digest_hex(),
                identity,
            ),
            Action::Control(Control::Decide {
                challenge,
                allow,
                source,
            }) => gate.decide(challenge, allow, source, arrival, identity),
            _ => Err("unauthorized"),
        }
    }
}

fn digest_png(base64: &str) -> Result<Value> {
    const LIMIT: usize = 256 * 1024;
    if base64.len() > LIMIT.div_ceil(3) * 4 {
        return Err(INVALID);
    }
    let bytes = STANDARD.decode(base64).map_err(|_| INVALID)?;
    if bytes.len() > LIMIT || !bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return Err(INVALID);
    }
    // Only a preview digest. Admission and PNG validation are in the signed worker.
    Ok(json!({"sha256":hex::encode(sha256_bytes(&bytes))}))
}

fn local(label: &str, url: &tauri::Url) -> bool {
    label == "main" && url.as_str() == "tauri://localhost/survey.html"
}

#[derive(Clone)]
struct Service(Result<Arc<Host>>);

#[tauri::command]
async fn survey_request(
    window: WebviewWindow,
    service: tauri::State<'_, Service>,
    ipc: tauri::ipc::Request<'_>,
) -> Result<Value> {
    let arrival = Moment::now();
    let host = service.0.clone()?;
    let page = host.lock()?.page;
    if !local(window.label(), &window.url().map_err(|_| "unauthorized")?) {
        return Err("unauthorized");
    }
    let tauri::ipc::InvokeBody::Json(Value::Object(body)) = ipc.body() else {
        return Err(INVALID);
    };
    if body.len() != 1 {
        return Err(INVALID);
    }
    let call = Call::parse(body.get("request").ok_or(INVALID)?.clone())?;
    // Revocation has no dependency on the worker pool or the focus of the
    // previous page. It contends only with an already admitted publication.
    if matches!(call.action, Action::Control(Control::Revoke {})) {
        return host.request(call, page, arrival);
    }
    let focused = window.is_focused().map_err(|_| UNAVAILABLE)?;
    host.session(page)?.focus(focused);
    let token = call.session.clone();
    let task = Arc::clone(&host);
    let response = tauri::async_runtime::spawn_blocking(move || task.request(call, page, arrival))
        .await
        .map_err(|_| UNAVAILABLE)??;
    // A navigation or revocation can occur between the worker's last check
    // and delivery to the WebView. Fence the response again at dispatch.
    let mut gate = host.session(page)?;
    if let Some(token) = token
        .as_deref()
        .or_else(|| response.get("session").and_then(Value::as_str))
    {
        gate.check(token)?;
    }
    Ok(response)
}

fn configured(app: &tauri::App) -> Result<Arc<Host>> {
    let pin = option_env!("LLMOS_SURVEY_PIN").ok_or(UNAVAILABLE)?;
    let paths = app.path();
    let dirs = Paths {
        home: paths.home_dir().map_err(|_| UNAVAILABLE)?,
        data: paths.app_data_dir().map_err(|_| UNAVAILABLE)?,
        downloads: paths.download_dir().map_err(|_| UNAVAILABLE)?,
        resources: paths.resource_dir().map_err(|_| UNAVAILABLE)?,
    };
    Host::open(dirs, pin).map(Arc::new)
}

pub fn run() {
    let mut context = tauri::generate_context!();
    let config = context.config_mut();
    let windows = &mut config.app.windows;
    if config.identifier != ID
        || windows.len() != 1
        || windows[0].label != "main"
        || !matches!(&windows[0].url, tauri::WebviewUrl::App(path) if path==std::path::Path::new("survey.html"))
    {
        eprintln!("巡检应用配置无效");
        std::process::exit(1);
    }
    // Use an explicit builder so even the first navigation and any pop-up
    // pass through the host policy. No dev server or generic app fallback.
    let window = windows.remove(0);
    config.build.dev_url = None;
    let result = tauri::Builder::default()
        .setup(move |app| {
            let service = Service(configured(app));
            app.manage(service.clone());
            let initial = service.clone();
            let win = WebviewWindowBuilder::from_config(app, &window)?
                .on_navigation(move |url| {
                    if let Ok(host) = &initial.0
                        && let Ok(mut gate) = host.lock()
                    {
                        gate.navigate(false);
                    }
                    local("main", url)
                })
                .on_new_window(|_, _| tauri::webview::NewWindowResponse::Deny)
                .build()?;
            win.on_window_event(move |event| {
                let Ok(host) = &service.0 else {
                    return;
                };
                if let Ok(mut gate) = host.lock() {
                    match event {
                        WindowEvent::Focused(focused) => gate.focus(*focused),
                        WindowEvent::Destroyed | WindowEvent::CloseRequested { .. } => {
                            gate.navigate(true)
                        }
                        _ => {}
                    }
                }
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![survey_request])
        .run(context);
    if result.is_err() {
        eprintln!("巡检应用启动失败");
        std::process::exit(1);
    }
}
