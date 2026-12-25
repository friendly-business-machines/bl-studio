use crate::model::{File, Project};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;

#[cfg(not(feature = "gpui"))]
pub const KEY: &str = "bl-studio.workspace.1";
pub fn window() -> web_sys::Window {
    web_sys::window().unwrap()
}
pub fn document() -> web_sys::Document {
    window().document().unwrap()
}
#[cfg(not(feature = "gpui"))]
pub fn load() -> Project {
    window()
        .local_storage()
        .ok()
        .flatten()
        .and_then(|s| s.get_item(KEY).ok().flatten())
        .and_then(|s| serde_json::from_str::<Project>(&s).ok())
        .filter(|p| !p.files.is_empty())
        .unwrap_or_else(Project::example)
}
#[cfg(not(feature = "gpui"))]
pub fn persist(project: &Project) -> bool {
    window()
        .local_storage()
        .ok()
        .flatten()
        .is_some_and(|store| {
            serde_json::to_string(project).is_ok_and(|json| store.set_item(KEY, &json).is_ok())
        })
}
pub fn download(path: &str, data: &[u8]) -> bool {
    let bytes = js_sys::Uint8Array::from(data);
    let parts = js_sys::Array::of1(&bytes);
    if let Ok(blob) = web_sys::Blob::new_with_u8_array_sequence(&parts)
        && let Ok(url) = web_sys::Url::create_object_url_with_blob(&blob)
    {
        let link: web_sys::HtmlAnchorElement =
            document().create_element("a").unwrap().unchecked_into();
        link.set_href(&url);
        link.set_download(path.rsplit('/').next().unwrap_or(path));
        link.click();
        let _ = web_sys::Url::revoke_object_url(&url);
    } else {
        return false;
    }
    true
}
pub use crate::model::valid_path;
pub async fn read_files(files: web_sys::FileList, folder: bool) -> Result<Project, JsValue> {
    let mut loaded = vec![];
    let mut name = String::new();
    for i in 0..files.length() {
        let f = files.get(i).unwrap();
        let mut path = f.name();
        if folder {
            let relative = js_sys::Reflect::get(&f, &"webkitRelativePath".into())?
                .as_string()
                .unwrap_or_default();
            if let Some((root, p)) = relative.split_once('/') {
                name = root.into();
                path = p.into();
            }
        }
        if !valid_path(&path) || !(path.ends_with(".bl") || path == "blkit.toml") {
            continue;
        }
        let text = JsFuture::from(f.text())
            .await?
            .as_string()
            .ok_or("Invalid text")?;
        loaded.push(File {
            path,
            text: text.replace("\r\n", "\n"),
        });
    }
    loaded.sort_by_key(|f| (!f.path.ends_with(".bl"), f.path.clone()));
    Ok(Project {
        name,
        files: loaded,
    })
}

#[cfg(feature = "gpui")]
pub async fn post<T: serde::de::DeserializeOwned>(
    url: &str,
    req: impl serde::Serialize,
) -> Result<T, String> {
    let unavailable = |_| "Cannot reach the BL Studio server.".to_string();
    let init = web_sys::RequestInit::new();
    init.set_method("POST");
    init.set_body(&JsValue::from_str(&serde_json::to_string(&req).unwrap()));
    let request = web_sys::Request::new_with_str_and_init(url, &init).map_err(unavailable)?;
    request
        .headers()
        .set("Content-Type", "application/json")
        .map_err(unavailable)?;
    request
        .headers()
        .set("X-BL-Studio", "1")
        .map_err(unavailable)?;
    let response: web_sys::Response = JsFuture::from(window().fetch_with_request(&request))
        .await
        .map_err(unavailable)?
        .unchecked_into();
    let body = JsFuture::from(response.text().map_err(unavailable)?)
        .await
        .map_err(unavailable)?
        .as_string()
        .unwrap_or_default();
    if !response.ok() {
        return Err(if body.is_empty() || body.starts_with('<') {
            "Cannot reach the BL Studio server.".into()
        } else {
            body
        });
    }
    serde_json::from_str(&body).map_err(|_| "Invalid response from the local server.".to_owned())
}

#[cfg(feature = "gpui")]
pub async fn delay(ms: i32) {
    let wait = js_sys::Promise::new(&mut |done, _| {
        let _ = window().set_timeout_with_callback_and_timeout_and_arguments_0(&done, ms);
    });
    let _ = JsFuture::from(wait).await;
}

#[cfg(feature = "gpui")]
pub fn prompt(message: &str, default: &str) -> Option<String> {
    window()
        .prompt_with_message_and_default(message, default)
        .ok()
        .flatten()
}
#[cfg(feature = "gpui")]
pub fn confirm(message: &str) -> bool {
    window().confirm_with_message(message).unwrap_or(false)
}
#[cfg(feature = "gpui")]
use crate::protocol::*;

#[cfg(feature = "gpui")]
pub async fn git(req: GitRequest) -> Result<GitStatus, String> {
    post("/git", req).await
}
#[cfg(feature = "gpui")]
pub async fn agent(req: AgentRequest) -> Result<Reply, String> {
    post("/agent", req).await
}
#[cfg(feature = "gpui")]
pub async fn jobs(req: JobRequest) -> Result<JobList, String> {
    post("/jobs", req).await
}
