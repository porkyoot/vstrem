//! Asynchronous UDP OSC/VMC receiver binding `127.0.0.1:<port>` by default (`39539`).

use std::net::{IpAddr, Ipv4Addr, SocketAddr};

use tokio::net::UdpSocket;
use tokio::sync::{mpsc, watch};
use vstrem_domain::{AppEvent, OscStatus};

use super::osc_vmc::decode_vmc_bytes;
use crate::error::AdapterError;

/// Runs a non-blocking UDP OSC/VMC receiver loop on `127.0.0.1:port`, forwarding decoded
/// [`AppEvent`]s over `tx` until `shutdown` transitions to `true`.
///
/// # Errors
///
/// Returns [`AdapterError::Osc`] if the UDP socket cannot be bound.
pub async fn run_osc_udp_listener(
    port: u16,
    tx: mpsc::Sender<AppEvent>,
    shutdown: watch::Receiver<bool>,
) -> Result<(), AdapterError> {
    run_osc_udp_listener_on(IpAddr::V4(Ipv4Addr::LOCALHOST), port, tx, shutdown).await
}

/// Runs a non-blocking UDP OSC/VMC receiver loop on `bind_ip:port`, forwarding decoded
/// [`AppEvent`]s over `tx` until `shutdown` transitions to `true`.
///
/// # Errors
///
/// Returns [`AdapterError::Osc`] if the UDP socket cannot be bound.
pub async fn run_osc_udp_listener_on(
    bind_ip: IpAddr,
    port: u16,
    tx: mpsc::Sender<AppEvent>,
    mut shutdown: watch::Receiver<bool>,
) -> Result<(), AdapterError> {
    let bind_addr = SocketAddr::new(bind_ip, port);
    let socket = UdpSocket::bind(bind_addr)
        .await
        .map_err(|e| AdapterError::Osc(format!("bind {bind_addr}: {e}")))?;
    let local_port = socket.local_addr().map_or(port, |a| a.port());
    tracing::info!(port = local_port, "osc_udp_listening");
    let _ = tx
        .send(AppEvent::SetOscStatus(OscStatus::Listening {
            port: local_port,
        }))
        .await;

    let mut buf = [0_u8; 4096];
    let mut receiving = false;
    loop {
        tokio::select! {
            recv = socket.recv_from(&mut buf) => {
                if let Ok((len, _peer)) = recv {
                    let events = decode_vmc_bytes(&buf[..len]);
                    if !events.is_empty() && !receiving {
                        receiving = true;
                        let _ = tx.send(AppEvent::SetOscStatus(OscStatus::Receiving { port: local_port })).await;
                    }
                    for ev in events {
                        if tx.send(ev).await.is_err() {
                            return Ok(());
                        }
                    }
                }
            }
            changed = shutdown.changed() => {
                if changed.is_err() || *shutdown.borrow() {
                    break;
                }
            }
        }
    }
    let _ = tx
        .send(AppEvent::SetOscStatus(OscStatus::Disconnected))
        .await;
    Ok(())
}

#[cfg(test)]
mod tests {
    use rosc::{OscMessage, OscPacket, OscType};
    use tokio::net::UdpSocket;
    use tokio::sync::{mpsc, watch};
    use vstrem_domain::{AppEvent, ArkitBlendshape};

    use super::run_osc_udp_listener;

    #[tokio::test]
    async fn receives_vmc_udp_packet_and_emits_domain_event()
    -> Result<(), Box<dyn std::error::Error>> {
        let probe = UdpSocket::bind("127.0.0.1:0").await?;
        let port = probe.local_addr()?.port();
        drop(probe);

        let (tx, mut rx) = mpsc::channel(16);
        let (shut_tx, shut_rx) = watch::channel(false);
        let handle = tokio::spawn(run_osc_udp_listener(port, tx, shut_rx));

        // Wait for Listening status event.
        let first = rx.recv().await;
        assert!(matches!(first, Some(AppEvent::SetOscStatus(_))));

        let sender = UdpSocket::bind("127.0.0.1:0").await?;
        let packet = OscPacket::Message(OscMessage {
            addr: "/VMC/Ext/Blend/Val".to_owned(),
            args: vec![OscType::String("aa".to_owned()), OscType::Float(0.7)],
        });
        let bytes = rosc::encoder::encode(&packet)?;
        sender.send_to(&bytes, ("127.0.0.1", port)).await?;

        let mut got_jaw = false;
        for _ in 0..4 {
            let Ok(Some(ev)) =
                tokio::time::timeout(std::time::Duration::from_millis(250), rx.recv()).await
            else {
                break;
            };
            if matches!(
                ev,
                AppEvent::SetBlendshape {
                    shape: ArkitBlendshape::JawOpen,
                    ..
                }
            ) {
                got_jaw = true;
                break;
            }
        }
        assert!(got_jaw);
        let _ = shut_tx.send(true);
        handle.await??;
        Ok(())
    }
}
