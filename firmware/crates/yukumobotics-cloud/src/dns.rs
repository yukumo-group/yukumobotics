//! SoftAP 上把所有 A 查询答成热点地址，触发手机 captive portal。

use std::net::UdpSocket;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use log::{info, warn};

static RUNNING: AtomicBool = AtomicBool::new(false);
static AP_IP: Mutex<[u8; 4]> = Mutex::new([192, 168, 4, 1]);

pub fn start(ap_ip: [u8; 4]) -> Result<(), String> {
    if RUNNING.swap(true, Ordering::SeqCst) {
        if let Ok(mut slot) = AP_IP.lock() {
            *slot = ap_ip;
        }
        return Ok(());
    }
    if let Ok(mut slot) = AP_IP.lock() {
        *slot = ap_ip;
    }
    thread::Builder::new()
        .name("dns-hijack".into())
        .stack_size(4096)
        .spawn(serve)
        .map_err(|err| {
            RUNNING.store(false, Ordering::SeqCst);
            format!("dns thread: {err}")
        })?;
    info!(
        "DNS hijack on {}.{}.{}.{}",
        ap_ip[0], ap_ip[1], ap_ip[2], ap_ip[3]
    );
    Ok(())
}

pub fn stop() {
    RUNNING.store(false, Ordering::SeqCst);
}

fn serve() {
    let socket = match UdpSocket::bind("0.0.0.0:53") {
        Ok(socket) => socket,
        Err(err) => {
            warn!("DNS bind: {err}");
            RUNNING.store(false, Ordering::SeqCst);
            return;
        }
    };
    let _ = socket.set_read_timeout(Some(Duration::from_millis(250)));
    let mut buf = [0u8; 512];
    while RUNNING.load(Ordering::SeqCst) {
        match socket.recv_from(&mut buf) {
            Ok((len, from)) => {
                if let Some(reply) = answer(&buf[..len]) {
                    let _ = socket.send_to(&reply, from);
                }
            }
            Err(_) => {}
        }
    }
}

fn answer(req: &[u8]) -> Option<Vec<u8>> {
    if req.len() < 12 {
        return None;
    }
    let flags = u16::from_be_bytes([req[2], req[3]]);
    if flags & 0x7800 != 0 {
        return None;
    }
    let qd = u16::from_be_bytes([req[4], req[5]]) as usize;
    if qd == 0 {
        return None;
    }
    let mut reply = req.to_vec();
    reply[2] = (req[2] | 0x80) & !0x02;
    reply[3] = 0x80;
    let ip = AP_IP
        .lock()
        .ok()
        .map(|slot| *slot)
        .unwrap_or([192, 168, 4, 1]);
    let mut offset = 12;
    let mut answers = 0u16;
    for _ in 0..qd {
        let name_at = offset;
        offset = skip_name(req, offset)?;
        if offset + 4 > req.len() {
            return None;
        }
        let qtype = u16::from_be_bytes([req[offset], req[offset + 1]]);
        offset += 4;
        if qtype != 1 || name_at > 0x3FFF {
            continue;
        }
        let ptr = 0xC000 | (name_at as u16);
        reply.extend_from_slice(&ptr.to_be_bytes());
        reply.extend_from_slice(&1u16.to_be_bytes());
        reply.extend_from_slice(&1u16.to_be_bytes());
        reply.extend_from_slice(&30u32.to_be_bytes());
        reply.extend_from_slice(&4u16.to_be_bytes());
        reply.extend_from_slice(&ip);
        answers += 1;
    }
    reply[6..8].copy_from_slice(&answers.to_be_bytes());
    reply[8] = 0;
    reply[9] = 0;
    reply[10] = 0;
    reply[11] = 0;
    Some(reply)
}

fn skip_name(packet: &[u8], mut offset: usize) -> Option<usize> {
    loop {
        let len = *packet.get(offset)?;
        if len == 0 {
            return Some(offset + 1);
        }
        if len & 0xC0 == 0xC0 {
            return Some(offset + 2);
        }
        offset += 1 + len as usize;
        if offset > packet.len() {
            return None;
        }
    }
}
