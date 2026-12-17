use std::net::{Ipv4Addr, SocketAddr};
use std::sync::Arc;

use anyhow::{Context, Result};
use dp_protocol::controller::{ControllerKind, ControllerInfo, Transport};
use serde_json::{Value, json};
use tokio::net::UdpSocket;

use super::dsx::{self, Action};
use super::packet::{Packet, Reply, Target};
use crate::app::Shared;
use crate::session::{SessionCommand, SessionHandle};

/// Listens on `127.0.0.1:port` until the task is aborted.
pub async fn serve(shared: Arc<Shared>, port: u16) -> Result<()> {
    let socket = UdpSocket::bind(SocketAddr::from((Ipv4Addr::LOCALHOST, port)))
        .await
        .with_context(|| format!("binding the remote API to port {port}"))?;
    tracing::info!(port, "remote API listening");
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let (n, from) = socket.recv_from(&mut buf).await?;
        let reply = handle(&shared, &buf[..n]);
        let bytes = serde_json::to_vec(&reply).unwrap_or_default();
        if let Err(err) = socket.send_to(&bytes, from).await {
            tracing::debug!(%err, "remote API reply was not delivered");
        }
    }
}

fn handle(shared: &Shared, bytes: &[u8]) -> Value {
    let value: Value = match serde_json::from_slice(bytes) {
        Ok(v) => v,
        Err(err) => return json!(Reply { ok: false, error: Some(err.to_string()), controllers: vec![] }),
    };
    let sessions = shared.sessions.lock().expect("sessions");
    if dsx::is_dsx(&value) {
        return handle_dsx(&sessions, &value);
    }
    let packet: Packet = match serde_json::from_value(value) {
        Ok(p) => p,
        Err(err) => return json!(Reply { ok: false, error: Some(err.to_string()), controllers: vec![] }),
    };
    let targets: Vec<_> = match &packet.controller {
        None => sessions.iter().collect(),
        Some(Target::Index(i)) => sessions.iter().skip(*i).take(1).collect(),
        Some(Target::Id(id)) => sessions.iter().filter(|s| &s.id == id).collect(),
    };
    if targets.is_empty() {
        return json!(Reply { ok: false, error: Some("no such controller".into()), controllers: vec![] });
    }
    let patch = packet.patch();
    for session in &targets {
        if packet.reset {
            let _ = session.commands.send(SessionCommand::RemoteReset);
        }
        let _ = session.commands.send(SessionCommand::Remote(patch.clone()));
    }
    json!(Reply { ok: true, error: None, controllers: targets.iter().map(|s| s.id.clone()).collect() })
}

fn handle_dsx(sessions: &[SessionHandle], value: &Value) -> Value {
    let mut diagnostics = Vec::new();
    for action in dsx::parse(value) {
        let (index, command) = match action {
            Action::Status => continue,
            Action::Patch(index, patch) => (index, SessionCommand::Remote(patch)),
            Action::Reset(index) => (index, SessionCommand::RemoteReset),
            Action::Unsupported(what) => {
                diagnostics.push(format!("Unsupported: {what}"));
                continue;
            }
        };
        match sessions.get(index.unwrap_or(0)) {
            Some(session) => {
                let _ = session.commands.send(command);
            }
            None => diagnostics.push("NoController".into()),
        }
    }
    let devices = sessions.iter().enumerate().map(|(i, s)| device(i, &s.info.borrow())).collect();
    dsx::reply(devices, diagnostics)
}

fn device(index: usize, info: &ControllerInfo) -> Value {
    let device_type = match info.kind {
        ControllerKind::DualSense => 0,
        ControllerKind::DualSenseEdge => 1,
        ControllerKind::DualShock4 => 2,
        ControllerKind::Xbox | ControllerKind::Generic => 3,
    };
    json!({
        "Index": index,
        "MacAddress": info.id.as_str(),
        "DeviceType": device_type,
        "ConnectionType": if info.transport == Transport::Bluetooth { 1 } else { 0 },
        "BatteryLevel": info.battery.map(|b| b.percent).unwrap_or(0),
        "IsSupportAT": info.kind.has_adaptive_triggers(),
        "IsSupportLightBar": true,
        "IsSupportPlayerLED": info.kind.has_adaptive_triggers(),
        "IsSupportMicLED": info.kind.has_adaptive_triggers(),
    })
}
