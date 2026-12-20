//! Prompt enhancement with a server of the user's own ([`TextProvider::OwnServer`]): any that answers the Chat
//! Completions requests OpenAI's API takes, as Ollama, LM Studio, llama.cpp, vLLM and company gateways do.
//!
//! Its address ([`super::EnhanceSettings::server_url`]) is read leniently ([`base`]). Its key is optional, and both
//! the key and the prompt go to that address only.

use std::net::IpAddr;

use super::{MAX_MODEL_ID, TextProvider, chat_request, checked_key, checked_prompt, parse_models};
use crate::{Error, Request, Result, Transport};

/// Longest address accepted.
const MAX_ADDRESS: usize = 2048;

/// What requests go under, from the address typed: `http://localhost:11434/v1` for `localhost:11434`. The scheme may
/// be left out (http for a server nearby, https for one on the internet); an address without a path gets `/v1`, where
/// these servers have the API; and the address of one of its endpoints is read as the API's.
pub fn base(address: &str) -> Result<String> {
    let typed = address.trim();
    if typed.is_empty() {
        return Err(Error::Config("your own server needs its address, such as http://localhost:11434".into()));
    }
    if typed.len() > MAX_ADDRESS || typed.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err(Error::Config("the server's address has a space in it, or is too long".into()));
    }
    let (scheme, rest) = match typed.split_once("://") {
        Some((scheme, rest)) => (scheme.to_ascii_lowercase(), rest),
        None if nearby(host(typed.split('/').next().unwrap_or(""))) => ("http".to_string(), typed),
        None => ("https".to_string(), typed),
    };
    if scheme != "http" && scheme != "https" {
        return Err(Error::Config("the server's address must start with http:// or https://".into()));
    }
    let (authority, path) = rest.split_once('/').unwrap_or((rest, ""));
    // Not repeated in the message: what is before the @ may be a password.
    if authority.contains('@') {
        return Err(Error::Config("the server's address has a user name or password in it: use the server's API key instead".into()));
    }
    if host(authority).is_empty() || rest.contains(['?', '#', '\\']) {
        return Err(Error::Config("that is not a server's address: it looks like http://localhost:11434".into()));
    }
    let path = format!("/{}", path.trim_matches('/'));
    let path = ["/chat/completions", "/completions", "/models"].iter().find_map(|end| path.strip_suffix(end)).unwrap_or(&path).trim_end_matches('/');
    Ok(format!("{scheme}://{authority}{}", if path.is_empty() { "/v1" } else { path }))
}

/// Would the prompt and the key cross the internet unencrypted: plain http to a server that isn't nearby?
pub fn exposed(address: &str) -> bool {
    base(address).is_ok_and(|base| base.strip_prefix("http://").is_some_and(|rest| !nearby(host(rest.split('/').next().unwrap_or("")))))
}

/// The host of `host:port`, without the brackets around an IPv6 one.
fn host(authority: &str) -> &str {
    match authority.strip_prefix('[') {
        Some(rest) => rest.split(']').next().unwrap_or(""),
        None => authority.split(':').next().unwrap_or(""),
    }
}

/// Is `host` this computer, or one on the local network (a private address, or a name only the network knows)?
fn nearby(host: &str) -> bool {
    match host.parse::<IpAddr>() {
        // 100.64.0.0/10 is what private overlay networks hand out.
        Ok(IpAddr::V4(ip)) => ip.is_loopback() || ip.is_private() || ip.is_link_local() || matches!(ip.octets(), [100, 64..=127, ..]),
        Ok(IpAddr::V6(ip)) => ip.is_loopback() || ip.is_unique_local() || ip.is_unicast_link_local(),
        Err(_) => {
            let host = host.to_ascii_lowercase();
            !host.contains('.') || [".localhost", ".local", ".lan", ".internal"].iter().any(|end| host.ends_with(end))
        }
    }
}

/// A model id the server can be asked for: any name it lists (some are a file's path), as it goes in the request's
/// JSON only.
pub(super) fn model_id(model: &str) -> Result<String> {
    let id = model.trim();
    if id.is_empty() {
        return Err(Error::Config("choose your own server's model in Preferences › Generative AI › Prompt Enhancement".into()));
    }
    if id.len() > MAX_MODEL_ID || id.chars().any(char::is_control) {
        return Err(Error::Config("that is not a model id".into()));
    }
    Ok(id.to_string())
}

/// `key`, checked; empty when there is none.
fn optional_key(key: &str) -> Result<String> {
    if key.trim().is_empty() { Ok(String::new()) } else { checked_key(TextProvider::OwnServer, key) }
}

/// The request that asks the server at `address` to have `model` rewrite `prompt` following `system`.
pub fn request(address: &str, model: &str, key: &str, system: &str, prompt: &str, timeout_seconds: u64) -> Result<Request> {
    let url = format!("{}/chat/completions", base(address)?);
    let request = chat_request(&url, &model_id(model)?, &optional_key(key)?, system, checked_prompt(prompt)?);
    Ok(request.timeout(timeout_seconds.saturating_add(2)))
}

/// The request that lists the models of the server at `address`.
pub fn models_request(address: &str, key: &str) -> Result<Request> {
    let request = Request::get(format!("{}/models", base(address)?));
    let key = optional_key(key)?;
    Ok(if key.is_empty() { request } else { request.header("Authorization", &format!("Bearer {key}")) }.timeout(30))
}

/// The models the server at `address` has for enhancing.
pub fn list_models(transport: &dyn Transport, address: &str, key: &str) -> Result<Vec<String>> {
    let request = models_request(address, key)?;
    let response = transport.send(&request).map_err(|e| Error::Network(format!("Could not reach {}: {e}", whereabouts(address))))?;
    parse_models(TextProvider::OwnServer, response.status, &response.body)
}

/// The server, for a message that it didn't answer.
pub(super) fn whereabouts(address: &str) -> String {
    format!("your server at {} (is it running?)", base(address).unwrap_or_default())
}

/// `text` without the reasoning some models write ahead of their answer, up to `</think>` (the opening tag may be
/// missing: it can be part of what the server asked the model). Empty when the reasoning never ended.
pub(super) fn without_reasoning(text: &str) -> &str {
    match text.rsplit_once("</think>") {
        Some((_, answer)) => answer,
        None if text.trim_start().starts_with("<think>") => "",
        None => text,
    }
}
