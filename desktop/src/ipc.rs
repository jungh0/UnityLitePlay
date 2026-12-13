use crate::lite_play::Shared;
use futures_util::{SinkExt, StreamExt};
use serde_json::Value;
use std::{io, time::Duration};
use tokio::{
    io::{AsyncRead, AsyncWrite},
    time::timeout,
};
use tokio_util::codec::{Framed, LinesCodec};

async fn serve(
    stream: impl AsyncRead + AsyncWrite + Unpin,
    lite_play: Shared,
    commands: bool,
    pid: u32,
) {
    let mut socket = Framed::new(stream, LinesCodec::new_with_max_length(65536));
    let Ok(Some(Ok(line))) = timeout(Duration::from_secs(4), socket.next()).await else {
        return;
    };
    let Ok(first) = serde_json::from_str::<Value>(&line) else {
        return;
    };
    if commands {
        let reply = lite_play.lock().unwrap().cli(&first).to_string();
        let _ = timeout(Duration::from_secs(4), socket.send(reply)).await;
        return;
    }
    if first["type"] != "hello" || first["pid"] != pid {
        return;
    }
    let Some(path) = first["path"].as_str().filter(|s| !s.is_empty()) else {
        return;
    };
    let key = crate::discovery::key(path);
    let (tx, mut rx) = tokio::sync::mpsc::channel(64);
    let session = tx.downgrade();
    lite_play.lock().unwrap().connect(path, pid, tx);
    loop {
        tokio::select! {
            message=rx.recv()=>{
                let Some(m)=message else{break};
                if !matches!(timeout(Duration::from_secs(3),socket.send(m.to_string())).await,Ok(Ok(()))){break;}
            }
            item=socket.next()=>{
                let Some(Ok(line))=item else{break};
                let Ok(m)=serde_json::from_str(&line) else{break};
                let mut state=lite_play.lock().unwrap();
                let p=state.projects.get_mut(&key).unwrap();
                if p.channel.as_ref().is_none_or(|c|!session.upgrade().is_some_and(|s|s.same_channel(c))){break;}
                p.receive(&m);
            }
        }
    }
    let mut state = lite_play.lock().unwrap();
    let p = state.projects.get_mut(&key).unwrap();
    if p.channel
        .as_ref()
        .is_some_and(|c| session.upgrade().is_some_and(|s| s.same_channel(c)))
    {
        p.disconnect();
    }
}

#[cfg(windows)]
mod platform {
    use super::*;
    use std::{os::windows::io::AsRawHandle, ptr::null_mut};
    use tokio::net::windows::named_pipe::{NamedPipeServer, ServerOptions};
    use windows_sys::Win32::{
        Foundation::{CloseHandle, LocalFree},
        Security::{
            Authorization::ConvertStringSecurityDescriptorToSecurityDescriptorW,
            SECURITY_ATTRIBUTES,
        },
        System::{
            Pipes::GetNamedPipeClientProcessId,
            Threading::{
                OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
            },
        },
    };
    pub type Listener = NamedPipeServer;
    pub fn open(commands: bool, first: bool) -> io::Result<Listener> {
        let name = if commands {
            r"\\.\pipe\LitePlay.Commands.2"
        } else {
            r"\\.\pipe\LitePlay.Desktop.2"
        };
        // Protected DACL. Only the object's owner has access, and remote clients are rejected.
        let acl: Vec<u16> = "D:P(A;;GA;;;OW)\0".encode_utf16().collect();
        unsafe {
            let mut desc = null_mut();
            if ConvertStringSecurityDescriptorToSecurityDescriptorW(
                acl.as_ptr(),
                1,
                &mut desc,
                null_mut(),
            ) == 0
            {
                return Err(io::Error::last_os_error());
            }
            let mut attrs = SECURITY_ATTRIBUTES {
                nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
                lpSecurityDescriptor: desc,
                bInheritHandle: 0,
            };
            let result = ServerOptions::new()
                .first_pipe_instance(first)
                .reject_remote_clients(true)
                .create_with_security_attributes_raw(
                    name,
                    (&mut attrs as *mut SECURITY_ATTRIBUTES).cast(),
                );
            LocalFree(desc);
            result
        }
    }
    fn unity_pid(pipe: &Listener) -> Option<u32> {
        unsafe {
            let mut pid = 0;
            if GetNamedPipeClientProcessId(pipe.as_raw_handle(), &mut pid) == 0 {
                return None;
            }
            let proc = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if proc.is_null() {
                return None;
            }
            let mut name = [0u16; 2048];
            let mut size = name.len() as u32;
            let ok = QueryFullProcessImageNameW(proc, 0, name.as_mut_ptr(), &mut size);
            CloseHandle(proc);
            if ok == 0 {
                return None;
            }
            String::from_utf16_lossy(&name[..size as usize])
                .to_lowercase()
                .ends_with(r"\unity.exe")
                .then_some(pid)
        }
    }
    pub async fn listen(mut pipe: Listener, commands: bool, lite_play: Shared) -> io::Result<()> {
        loop {
            pipe.connect().await?;
            let stream = pipe;
            pipe = open(commands, false)?;
            let pid = if commands {
                0
            } else if let Some(pid) = unity_pid(&stream) {
                pid
            } else {
                continue;
            };
            tokio::spawn(serve(stream, lite_play.clone(), commands, pid));
        }
    }
}

#[cfg(target_os = "macos")]
mod platform {
    use super::*;
    use std::{fs, os::unix::fs::PermissionsExt};
    pub type Listener = tokio::net::UnixListener;
    pub fn open(commands: bool, _first: bool) -> io::Result<Listener> {
        let dir = std::env::home_dir()
            .ok_or(io::ErrorKind::NotFound)?
            .join(".LitePlay");
        fs::create_dir_all(&dir)?;
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o700))?;
        let path = dir.join(if commands {
            "commands.sock"
        } else {
            "desktop.sock"
        });
        if matches!(std::os::unix::net::UnixStream::connect(&path),Err(e) if e.kind()==io::ErrorKind::ConnectionRefused)
        {
            fs::remove_file(&path)?;
        }
        Listener::bind(path)
    }
    pub async fn listen(socket: Listener, commands: bool, lite_play: Shared) -> io::Result<()> {
        loop {
            let (stream, _) = socket.accept().await?;
            let Ok(cred) = stream.peer_cred() else {
                continue;
            };
            let Some(pid) = cred.pid() else { continue };
            tokio::spawn(serve(stream, lite_play.clone(), commands, pid as u32));
        }
    }
}

pub async fn start(lite_play: Shared) -> io::Result<()> {
    let editor = platform::open(false, true)?;
    let cli = platform::open(true, true)?;
    for (listener, commands) in [(editor, false), (cli, true)] {
        let shared = lite_play.clone();
        tokio::spawn(async move {
            if let Err(e) = platform::listen(listener, commands, shared).await {
                crate::trace(&e.to_string());
            }
        });
    }
    Ok(())
}
