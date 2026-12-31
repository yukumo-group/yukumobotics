//! 在局域网发布 `yukumo-xxxx.local` A 记录。不引入额外 ESP-IDF 组件。

use std::net::{Ipv4Addr, SocketAddrV4, UdpSocket};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use log::{info, warn};

use super::identity;

static RUNNING: AtomicBool = AtomicBool::new(false);
static STA_IP: Mutex<[u8; 4]> = Mutex::new([0, 0, 0, 0]);

pub fn start(ip: Ipv4Addr) -> Result<(), String> {
    set_ip(ip);
    if RUNNING.swap(true, Ordering::SeqCst) {
        announce();
        return Ok(());
    }
    thread::Builder::new()
        .name("mdns".into())
        .stack_size(6144)
        .spawn(serve)
        .map_err(|err| {
            RUNNING.store(false, Ordering::SeqCst);
            format!("mdns thread: {err}")
        })?;
    info!("mDNS {}", identity::get().local_name());
    Ok(())
}

pub fn set_ip(ip: Ipv4Addr) {
    if let Ok(mut slot) = STA_IP.lock() {
        *slot = ip.octets();
    }
}

fn announce() {
    if let Ok(socket) = UdpSocket::bind("0.0.0.0:0") {
        let _ = socket.set_multicast_ttl_v4(255);
        if let Some(packet) = announcement() {
            let dest = SocketAddrV4::new(Ipv4Addr::new(224, 0, 0, 251), 5353);
            let _ = socket.send_to(&packet, dest);
        }
    }
}

fn serve() {
    let socket = match UdpSocket::bind("0.0.0.0:5353") {
        Ok(socket) => socket,
        Err(err) => {
            warn!("mDNS bind: {err}");
            RUNNING.store(false, Ordering::SeqCst);
            return;
        }
    };
    let group = Ipv4Addr::new(224, 0, 0, 251);
    if let Err(err) = socket.join_multicast_v4(&group, &Ipv4Addr::UNSPECIFIED) {
        warn!("mDNS join: {err}");
    }
    let _ = socket.set_read_timeout(Some(Duration::from_millis(400)));
    announce();
    let mut buf = [0u8; 512];
    let mut ticks = 0u32;
    while RUNNING.load(Ordering::SeqCst) {
        match socket.recv_from(&mut buf) {
            Ok((len, from)) => {
                if let Some(reply) = answer(&buf[..len]) {
                    let _ = socket.send_to(&reply, from);
                    let dest = SocketAddrV4::new(group, 5353);
                    let _ = socket.send_to(&reply, dest);
                }
            }
            Err(_) => {
                ticks = ticks.saturating_add(1);
                if ticks % 25 == 0 {
                    announce();
                }
            }
        }
    }
}

fn answer(req: &[u8]) -> Option<Vec<u8>> {
    if req.len() < 12 {
        return None;
    }
    let flags = u16::from_be_bytes([req[2], req[3]]);
    if flags & 0x8000 != 0 {
        return None;
    }
    let qd = u16::from_be_bytes([req[4], req[5]]) as usize;
    if qd == 0 {
        return None;
    }
    let host = identity::get().hostname.as_str();
    let mut offset = 12;
    let mut matched = false;
    for _ in 0..qd {
        let name = read_name(req, &mut offset)?;
        if offset + 4 > req.len() {
            return None;
        }
        let qtype = u16::from_be_bytes([req[offset], req[offset + 1]]);
        offset += 4;
        if (qtype == 1 || qtype == 255) && is_our_name(&name, host) {
            matched = true;
        }
    }
    if matched { announcement() } else { None }
}

fn announcement() -> Option<Vec<u8>> {
    let ip = STA_IP.lock().ok().map(|slot| *slot)?;
    if ip == [0, 0, 0, 0] {
        return None;
    }
    let host = identity::get().hostname.as_str();
    let mut packet = Vec::with_capacity(64);
    packet.extend_from_slice(&0u16.to_be_bytes());
    packet.extend_from_slice(&0x8400u16.to_be_bytes());
    packet.extend_from_slice(&0u16.to_be_bytes());
    packet.extend_from_slice(&1u16.to_be_bytes());
    packet.extend_from_slice(&0u16.to_be_bytes());
    packet.extend_from_slice(&0u16.to_be_bytes());
    write_name(&mut packet, host);
    packet.extend_from_slice(&1u16.to_be_bytes());
    packet.extend_from_slice(&0x8001u16.to_be_bytes());
    packet.extend_from_slice(&120u32.to_be_bytes());
    packet.extend_from_slice(&4u16.to_be_bytes());
    packet.extend_from_slice(&ip);
    Some(packet)
}

fn is_our_name(name: &str, host: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower == host || lower == format!("{host}.local")
}

fn write_name(packet: &mut Vec<u8>, host: &str) {
    packet.push(host.len() as u8);
    packet.extend_from_slice(host.as_bytes());
    packet.push(5);
    packet.extend_from_slice(b"local");
    packet.push(0);
}

fn read_name(packet: &[u8], offset: &mut usize) -> Option<String> {
    let mut labels = Vec::new();
    let mut jumped = false;
    let mut cursor = *offset;
    let mut hops = 0;
    loop {
        let len = *packet.get(cursor)?;
        if len == 0 {
            if !jumped {
                *offset = cursor + 1;
            }
            break;
        }
        if len & 0xC0 == 0xC0 {
            let next = (((len as usize) & 0x3F) << 8) | *packet.get(cursor + 1)? as usize;
            if !jumped {
                *offset = cursor + 2;
            }
            cursor = next;
            jumped = true;
            hops += 1;
            if hops > 8 {
                return None;
            }
            continue;
        }
        cursor += 1;
        let end = cursor + len as usize;
        let label = packet.get(cursor..end)?;
        labels.push(std::str::from_utf8(label).ok()?.to_string());
        cursor = end;
    }
    Some(labels.join("."))
}
