use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

pub const DIR_NAME: &str = "discord-phoenix-automation";
const REPLY_TIMEOUT: Duration = Duration::from_secs(120);
const LEASE: Duration = Duration::from_secs(180);
const MAX_LINE: u64 = 1 << 20;

pub struct Request {
    pub tool: String,
    pub args: Value,
    reply: Sender<Result<Value, String>>,
}

impl Request {
    pub fn reply(self, r: Result<Value, String>) {
        let _ = self.reply.send(r);
    }
}

struct Lease {
    owner: String,
    until: Instant,
}

pub struct Server {
    rx: Receiver<Request>,
    pub socket: PathBuf,
    token_file: PathBuf,
}

impl Server {
    pub fn try_next(&self) -> Option<Request> {
        self.rx.try_recv().ok()
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.socket);
        let _ = std::fs::remove_file(&self.token_file);
    }
}

pub fn dir() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).filter(|p| p.is_absolute())?;
    Some(base.join(DIR_NAME))
}

pub fn token_path(socket: &Path) -> PathBuf {
    socket.with_extension("token")
}

fn random_token() -> std::io::Result<String> {
    let mut buf = [0u8; 32];
    std::fs::File::open("/dev/urandom")?.read_exact(&mut buf)?;
    Ok(buf.iter().map(|b| format!("{b:02x}")).collect())
}

fn same(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

pub fn start(name: &str) -> std::io::Result<Server> {
    let dir = dir().ok_or_else(|| std::io::Error::other("XDG_RUNTIME_DIR is not set"))?;
    std::fs::DirBuilder::new().recursive(true).mode(0o700).create(&dir)?;
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700))?;
    let socket = dir.join(format!("{name}.sock"));
    let token_file = token_path(&socket);
    if UnixStream::connect(&socket).is_ok() {
        return Err(std::io::Error::new(std::io::ErrorKind::AddrInUse, format!("{} is already served", socket.display())));
    }
    let _ = std::fs::remove_file(&socket);
    let token = random_token()?;
    let _ = std::fs::remove_file(&token_file);
    std::fs::OpenOptions::new().write(true).create_new(true).mode(0o600).open(&token_file)?.write_all(token.as_bytes())?;
    let listener = UnixListener::bind(&socket)?;
    std::fs::set_permissions(&socket, std::fs::Permissions::from_mode(0o600))?;
    let (tx, rx) = channel();
    let lease = Arc::new(Mutex::new(None::<Lease>));
    std::thread::Builder::new().name("automation-listen".into()).spawn(move || {
        for stream in listener.incoming().flatten() {
            let (tx, token, lease) = (tx.clone(), token.clone(), lease.clone());
            let _ = std::thread::Builder::new().name("automation-conn".into()).spawn(move || serve(stream, &tx, &token, &lease));
        }
    })?;
    tracing::warn!(socket = %socket.display(), "automation server listening");
    Ok(Server { rx, socket, token_file })
}

fn claim(lease: &Mutex<Option<Lease>>, session: &str, release: bool) -> Result<(), String> {
    let mut l = lease.lock().unwrap_or_else(|e| e.into_inner());
    let now = Instant::now();
    if let Some(cur) = l.as_ref()
        && cur.owner != session
        && cur.until > now
    {
        return Err(format!("instance busy: another session holds it for {} s more", (cur.until - now).as_secs()));
    }
    *l = (!release).then(|| Lease { owner: session.to_owned(), until: now + LEASE });
    Ok(())
}

fn serve(stream: UnixStream, tx: &Sender<Request>, token: &str, lease: &Mutex<Option<Lease>>) {
    let Ok(mut out) = stream.try_clone() else { return };
    let mut reader = BufReader::new(stream.take(u64::MAX));
    let mut line = String::new();
    loop {
        line.clear();
        reader.get_mut().set_limit(MAX_LINE);
        match reader.read_line(&mut line) {
            Ok(0) | Err(_) => return,
            Ok(_) => {}
        }
        let msg: Value = serde_json::from_str(&line).unwrap_or(Value::Null);
        let id = msg.get("id").cloned().unwrap_or(Value::Null);
        let reply = handle(&msg, tx, token, lease);
        let body = match reply {
            Ok(v) => json!({ "id": id, "ok": true, "result": v }),
            Err(e) => json!({ "id": id, "ok": false, "error": e }),
        };
        let mut text = body.to_string();
        text.push('\n');
        if out.write_all(text.as_bytes()).is_err() {
            return;
        }
    }
}

fn handle(msg: &Value, tx: &Sender<Request>, token: &str, lease: &Mutex<Option<Lease>>) -> Result<Value, String> {
    let given = msg.get("token").and_then(Value::as_str).unwrap_or_default();
    if !same(given, token) {
        return Err("bad token".into());
    }
    let tool = msg.get("tool").and_then(Value::as_str).ok_or("missing tool")?.to_owned();
    let session = msg.get("session").and_then(Value::as_str).filter(|s| !s.is_empty()).unwrap_or("anonymous");
    claim(lease, session, tool == "release")?;
    if tool == "release" {
        return Ok(json!({ "released": true }));
    }
    let args = msg.get("args").cloned().unwrap_or_else(|| json!({}));
    let (reply, wait) = channel();
    tx.send(Request { tool, args, reply }).map_err(|_| "Phoenix is shutting down".to_string())?;
    wait.recv_timeout(REPLY_TIMEOUT).map_err(|_| "Phoenix did not answer in time".to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_comparison_needs_an_exact_match() {
        assert!(same("abc", "abc"));
        assert!(!same("abc", "abd"));
        assert!(!same("abc", "abcd"));
        assert!(!same("", "a"));
    }

    #[test]
    fn a_lease_keeps_other_sessions_out_until_released() {
        let l = Mutex::new(None);
        assert!(claim(&l, "a", false).is_ok());
        assert!(claim(&l, "a", false).is_ok());
        assert!(claim(&l, "b", false).is_err());
        assert!(claim(&l, "b", true).is_err());
        assert!(claim(&l, "a", true).is_ok());
        assert!(claim(&l, "b", false).is_ok());
    }
}
