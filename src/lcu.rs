//! Conexión con la API local del cliente de LoL (LCU): HTTP + WebSocket.

use base64::Engine;
use serde_json::Value;
use std::net::TcpStream;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use tungstenite::client::IntoClientRequest;
use tungstenite::http::HeaderValue;
use tungstenite::stream::MaybeTlsStream;
use tungstenite::{Connector, Message, WebSocket};

const PRODUCT_SETTINGS: &str =
    r"C:\ProgramData\Riot Games\Metadata\league_of_legends.live\league_of_legends.live.product_settings.yaml";
const DEFAULT_INSTALL: &str = r"C:\Riot Games\League of Legends";

/// Carpeta de instalación del LoL según los metadatos de Riot (o la ruta por defecto).
pub fn install_dir() -> PathBuf {
    std::fs::read_to_string(PRODUCT_SETTINGS)
        .ok()
        .and_then(|s| {
            s.lines()
                .find_map(|l| l.trim().strip_prefix("product_install_full_path:"))
                .map(|p| PathBuf::from(p.trim().trim_matches('"')))
        })
        .unwrap_or_else(|| PathBuf::from(DEFAULT_INSTALL))
}

/// Modo de ventana del juego según sus ajustes: 0 = pantalla completa, 1 = ventana, 2 = sin bordes.
/// En pantalla completa exclusiva los overlays no se ven. None si no se encuentran los ajustes.
pub fn game_window_mode() -> Option<u8> {
    let dir = install_dir().join("Config");
    let from_json = std::fs::read_to_string(dir.join("PersistedSettings.json"))
        .ok()
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        .and_then(|v| {
            v["files"].as_array()?.iter().find_map(|f| {
                f["sections"].as_array()?.iter().filter(|s| s["name"] == "General").find_map(|s| {
                    s["settings"].as_array()?.iter().find(|x| x["name"] == "WindowMode")?["value"].as_str()?.parse().ok()
                })
            })
        });
    from_json.or_else(|| {
        std::fs::read_to_string(dir.join("game.cfg"))
            .ok()?
            .lines()
            .find_map(|l| l.trim().strip_prefix("WindowMode="))
            .and_then(|v| v.trim().parse().ok())
    })
}

/// Lee el lockfile (`LeagueClient:pid:puerto:contraseña:https`) si el cliente está abierto.
/// Si el cliente se cerró mal, el lockfile se queda en disco: entonces nadie escucha en el puerto
/// y se trata como cerrado (si no, se reintentaría sin fin y nunca se instalarían actualizaciones).
pub fn read_lockfile() -> Option<(u16, String)> {
    let txt = std::fs::read_to_string(install_dir().join("lockfile")).ok()?;
    let parts: Vec<&str> = txt.trim().split(':').collect();
    if parts.len() < 5 {
        return None;
    }
    let port: u16 = parts[2].parse().ok()?;
    let addr = std::net::SocketAddr::from(([127, 0, 0, 1], port));
    TcpStream::connect_timeout(&addr, Duration::from_millis(500)).ok()?;
    Some((port, parts[3].to_string()))
}

/// TLS para 127.0.0.1: el cliente y el juego usan certificados autofirmados de Riot.
/// Solo se usa con URLs fijas a 127.0.0.1 (nunca con hosts externos).
fn local_tls() -> Result<native_tls::TlsConnector, String> {
    native_tls::TlsConnector::builder()
        .danger_accept_invalid_certs(true)
        .danger_accept_invalid_hostnames(true)
        .build()
        .map_err(|e| e.to_string())
}

/// Cliente para la API del juego (puerto 2999): timeouts cortos porque se consulta desde el
/// hilo del overlay.
pub fn live_agent() -> Result<ureq::Agent, String> {
    Ok(ureq::AgentBuilder::new()
        .tls_connector(Arc::new(local_tls()?))
        .timeout_connect(Duration::from_millis(300))
        .timeout(Duration::from_secs(1))
        .redirects(0)
        .build())
}

/// GET a la API del juego (`/liveclientdata/...`).
pub fn live_get(agent: &ureq::Agent, path: &str) -> Result<Value, String> {
    agent
        .get(&format!("https://127.0.0.1:2999{path}"))
        .call()
        .map_err(|e| e.to_string())?
        .into_string()
        .map_err(|e| e.to_string())
        .and_then(|t| serde_json::from_str(&t).map_err(|e| e.to_string()))
}

pub struct Lcu {
    port: u16,
    auth: String,
    agent: ureq::Agent,
    tls: native_tls::TlsConnector,
}

impl Lcu {
    pub fn new(port: u16, password: &str) -> Result<Self, String> {
        let tls = local_tls()?;
        let agent = ureq::AgentBuilder::new()
            .tls_connector(Arc::new(tls.clone()))
            .timeout(Duration::from_secs(10))
            // La cabecera Authorization nunca debe salir de 127.0.0.1.
            .redirects(0)
            .build();
        let auth = format!(
            "Basic {}",
            base64::engine::general_purpose::STANDARD.encode(format!("riot:{password}"))
        );
        Ok(Self { port, auth, agent, tls })
    }

    pub fn request(&self, method: &str, path: &str, body: Option<&Value>) -> Result<Value, String> {
        let url = format!("https://127.0.0.1:{}{}", self.port, path);
        let req = self
            .agent
            .request(method, &url)
            .set("Authorization", &self.auth)
            .set("Accept", "application/json");
        let res = match body {
            Some(b) => req.set("Content-Type", "application/json").send_string(&b.to_string()),
            None => req.call(),
        };
        match res {
            Ok(r) => {
                let txt = r.into_string().map_err(|e| e.to_string())?;
                if txt.trim().is_empty() {
                    Ok(Value::Null)
                } else {
                    serde_json::from_str(&txt).map_err(|e| format!("{method} {path}: JSON inválido: {e}"))
                }
            }
            Err(ureq::Error::Status(code, r)) => {
                let txt = r.into_string().unwrap_or_default();
                Err(format!("{method} {path}: HTTP {code} {}", txt.chars().take(200).collect::<String>()))
            }
            Err(e) => Err(format!("{method} {path}: {e}")),
        }
    }

    pub fn get(&self, path: &str) -> Result<Value, String> {
        self.request("GET", path, None)
    }

    /// Descarga binaria (iconos de `/lol-game-data/assets/...`).
    pub fn get_bytes(&self, path: &str) -> Result<Vec<u8>, String> {
        let url = format!("https://127.0.0.1:{}{}", self.port, path);
        let r = self.agent.get(&url).set("Authorization", &self.auth).call().map_err(|e| format!("{path}: {e}"))?;
        let mut buf = Vec::new();
        std::io::Read::read_to_end(&mut r.into_reader(), &mut buf).map_err(|e| e.to_string())?;
        Ok(buf)
    }

    /// Jugadores de la partida en curso según la API del juego (puerto 2999, sin autenticación).
    pub fn live_players(&self) -> Result<Value, String> {
        live_get(&self.agent, "/liveclientdata/playerlist")
    }

    /// Abre el WebSocket y se suscribe a los eventos indicados.
    pub fn websocket(&self, events: &[&str]) -> Result<WebSocket<MaybeTlsStream<TcpStream>>, String> {
        let mut req = format!("wss://127.0.0.1:{}/", self.port)
            .into_client_request()
            .map_err(|e| e.to_string())?;
        req.headers_mut()
            .insert("Authorization", HeaderValue::from_str(&self.auth).map_err(|e| e.to_string())?);
        let stream = TcpStream::connect(("127.0.0.1", self.port)).map_err(|e| e.to_string())?;
        let (mut ws, _) =
            tungstenite::client_tls_with_config(req, stream, None, Some(Connector::NativeTls(self.tls.clone())))
                .map_err(|e| format!("WebSocket: {e}"))?;
        for ev in events {
            ws.send(Message::Text(format!("[5,\"{ev}\"]"))).map_err(|e| e.to_string())?;
        }
        Ok(ws)
    }
}
