//! 弹幕 WebSocket 的通用连接辅助。
//!
//! 从 DeskRadio 的 `bili/ws_client.rs` 抽出与 Tauri 无关的部分：
//! 弹幕主机并发探测与最优选择。连接生命周期、事件分发由调用方负责。

use serde_json::Value;
use std::time::Duration;

/// 弹幕主机探测超时：与参考项目 JLiverTool 对齐。
const HOST_PROBE_TIMEOUT_MS: u64 = 1500;

/// 探测单个弹幕主机的 TCP 连接延迟；失败或超时返回 None。
async fn probe_host_latency(host: &str, port: u64) -> Option<Duration> {
    let addr = format!("{host}:{port}");
    let start = std::time::Instant::now();
    match tokio::time::timeout(
        Duration::from_millis(HOST_PROBE_TIMEOUT_MS),
        tokio::net::TcpStream::connect(&addr),
    )
    .await
    {
        Ok(Ok(_stream)) => Some(start.elapsed()),
        Ok(Err(error)) => {
            log::debug!("主机探测失败 {addr}: {error}");
            None
        }
        Err(_) => {
            log::debug!("主机探测超时 {addr}");
            None
        }
    }
}

/// 从 `host_list` 中并发探测并选出延迟最低的主机；全部失败时回退首个。
///
/// 多主机选择可避开个别 CDN 节点不通或高延迟导致的连接慢与反复重连。
pub async fn select_best_danmu_host(hosts: &[Value]) -> Option<&Value> {
    if hosts.len() <= 1 {
        return hosts.first();
    }

    let probes = hosts.iter().map(|host| async move {
        let name = host
            .get("host")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let port = host.get("wss_port").and_then(Value::as_u64).unwrap_or(443);
        let latency = probe_host_latency(name, port).await;
        (host, latency)
    });
    let results = futures_util::future::join_all(probes).await;

    let mut best: Option<(&Value, Duration)> = None;
    for (host, latency) in results {
        let Some(latency) = latency else { continue };
        let name = host
            .get("host")
            .and_then(Value::as_str)
            .unwrap_or_default();
        log::debug!("主机探测 {name} {}ms", latency.as_millis());
        if best.is_none_or(|(_, best_latency)| latency < best_latency) {
            best = Some((host, latency));
        }
    }

    match best {
        Some((host, latency)) => {
            log::info!(
                "选用弹幕主机 {} ({}ms)",
                host.get("host").and_then(Value::as_str).unwrap_or_default(),
                latency.as_millis()
            );
            Some(host)
        }
        None => {
            log::warn!("所有弹幕主机探测失败，回退首个");
            hosts.first()
        }
    }
}
