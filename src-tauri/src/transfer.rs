use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use ring::aead::{Aad, LessSafeKey, Nonce, UnboundKey, CHACHA20_POLY1305};
use ring::hmac;
use ring::rand::{SecureRandom, SystemRandom};
use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::sync::Mutex;
use std::time::{Duration, Instant};

const MAX_BYTES: usize = 32 * 1024 * 1024;
const AAD: &[u8] = b"exameow-lan-v1";
const IO_TIMEOUT: Duration = Duration::from_secs(15);
type TransferResult<T> = Result<T, String>;

#[derive(Default)]
pub struct TransferReceiver(Mutex<Option<(TcpListener, [u8; 32], Instant)>>);

fn error(error: impl std::fmt::Display) -> String {
    error.to_string()
}

fn key(bytes: &[u8]) -> TransferResult<LessSafeKey> {
    UnboundKey::new(&CHACHA20_POLY1305, bytes)
        .map(LessSafeKey::new)
        .map_err(|_| "Invalid transfer key".into())
}

#[tauri::command]
pub fn transfer_listen(state: tauri::State<'_, TransferReceiver>) -> TransferResult<String> {
    let probe = UdpSocket::bind("0.0.0.0:0").map_err(error)?;
    probe.connect("192.168.1.1:9").map_err(error)?;
    let SocketAddr::V4(address) = probe.local_addr().map_err(error)? else {
        return Err("Connect to an IPv4 Wi-Fi network".into());
    };
    if !address.ip().is_private() {
        return Err("Connect both devices to the same private Wi-Fi network".into());
    }
    let listener = TcpListener::bind((*address.ip(), 0)).map_err(error)?;
    listener.set_nonblocking(true).map_err(error)?;
    let endpoint = listener.local_addr().map_err(error)?;
    let mut secret = [0; 32];
    SystemRandom::new().fill(&mut secret).map_err(|_| "Cannot create transfer key")?;
    *state.0.lock().map_err(error)? = Some((listener, secret, Instant::now()));
    Ok(format!("{endpoint}/{}", URL_SAFE_NO_PAD.encode(secret)))
}

#[tauri::command]
pub fn transfer_cancel(state: tauri::State<'_, TransferReceiver>) -> TransferResult<()> {
    state.0.lock().map_err(error)?.take();
    Ok(())
}

#[tauri::command]
pub async fn transfer_poll(state: tauri::State<'_, TransferReceiver>) -> TransferResult<Option<String>> {
    let (mut stream, secret) = {
        let mut pending = state.0.lock().map_err(error)?;
        let Some((listener, secret, started)) = pending.as_ref() else {
            return Err("Reception closed".into());
        };
        if started.elapsed() > Duration::from_secs(180) {
            pending.take();
            return Err("Transfer code expired".into());
        }
        match listener.accept() {
            Ok((stream, SocketAddr::V4(peer))) if peer.ip().is_private() => {
                let secret = *secret;
                pending.take();
                (stream, secret)
            }
            Ok(_) => return Ok(None),
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => return Ok(None),
            Err(e) => return Err(error(e)),
        }
    };
    tokio::task::spawn_blocking(move || {
        stream.set_read_timeout(Some(IO_TIMEOUT)).map_err(error)?;
        stream.set_write_timeout(Some(IO_TIMEOUT)).map_err(error)?;
        let mut header = [0; 16];
        stream.read_exact(&mut header).map_err(error)?;
        let length = u32::from_be_bytes(header[..4].try_into().unwrap()) as usize;
        if !(16..=MAX_BYTES + 16).contains(&length) {
            return Err("Invalid transfer size".into());
        }
        let mut encrypted = vec![0; length];
        stream.read_exact(&mut encrypted).map_err(error)?;
        let nonce = Nonce::assume_unique_for_key(header[4..].try_into().unwrap());
        let bytes = key(&secret)?.open_in_place(nonce, Aad::from(AAD), &mut encrypted)
            .map_err(|_| "Transfer could not be authenticated")?;
        let json = std::str::from_utf8(bytes).map_err(error)?.to_owned();
        let ack_key = hmac::Key::new(hmac::HMAC_SHA256, &secret);
        let ack = hmac::sign(&ack_key, &header[4..]);
        stream.write_all(ack.as_ref()).map_err(error)?;
        Ok(Some(json))
    }).await.map_err(error)?
}

#[tauri::command]
pub async fn transfer_send(code: String, payload: String) -> TransferResult<()> {
    tokio::task::spawn_blocking(move || {
        let (endpoint, secret) = code.trim().split_once('/').ok_or("Invalid transfer code")?;
        let address: SocketAddr = endpoint.parse().map_err(|_| "Invalid transfer address")?;
        if !matches!(address.ip(), std::net::IpAddr::V4(ip) if Ipv4Addr::is_private(&ip)) {
            return Err("Only private IPv4 destinations are allowed".into());
        }
        if payload.len() > MAX_BYTES {
            return Err("Transfer exceeds 32 MiB".into());
        }
        let secret = URL_SAFE_NO_PAD.decode(secret).map_err(error)?;
        let mut nonce = [0; 12];
        SystemRandom::new().fill(&mut nonce).map_err(|_| "Cannot encrypt transfer")?;
        let mut bytes = payload.into_bytes();
        key(&secret)?.seal_in_place_append_tag(Nonce::assume_unique_for_key(nonce), Aad::from(AAD), &mut bytes)
            .map_err(|_| "Cannot encrypt transfer")?;
        let mut stream = TcpStream::connect_timeout(&address, IO_TIMEOUT).map_err(error)?;
        stream.set_read_timeout(Some(IO_TIMEOUT)).map_err(error)?;
        stream.set_write_timeout(Some(IO_TIMEOUT)).map_err(error)?;
        stream.write_all(&(bytes.len() as u32).to_be_bytes()).map_err(error)?;
        stream.write_all(&nonce).map_err(error)?;
        stream.write_all(&bytes).map_err(error)?;
        let mut ack = [0; 32];
        stream.read_exact(&mut ack).map_err(error)?;
        let ack_key = hmac::Key::new(hmac::HMAC_SHA256, &secret);
        hmac::verify(&ack_key, &nonce, &ack).map_err(|_| "Receiver confirmation could not be authenticated")?;
        Ok(())
    }).await.map_err(error)?
}
