use axum::{
    http::StatusCode,
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
mod components;
mod convert;

use std::io::{Read, Write};
use std::time::Duration;

#[derive(Deserialize, Debug)]
struct ReporteRequest {
    tipo: String,
    #[serde(default)]
    codigo: String,
    #[serde(default)]
    cod_caja: serde_json::Value,
    #[serde(default)]
    created_at: String,
}

#[derive(Serialize)]
struct Mensaje {
    estado: String,
    mensaje: String,
}




 fn reporte(repor: &str) -> serialport::Result<Vec<u8>> {

     let port_name = "COM1"; // Cambia esto al nombre de tu puerto serie
    let baud_rate = 9600;
    let data_bits = serialport::DataBits::Eight;
    let paridad = serialport::Parity::None;
    let control_flujo = serialport::FlowControl::None;

    let mut port = serialport::new(port_name, baud_rate)
        .data_bits(data_bits)
        .parity(paridad)
        .flow_control(control_flujo)
        .timeout(Duration::from_millis(1000))
        .open()?;
    
let mut commando = if repor == "X" { "I0X" } else { "I0Z" };    


let reporte: Vec<u8> = components::emitir_reporte::emitir_reporte(commando, 0x02, 0x03);

println!("Enviando bytes: {:02X?}", reporte);

port.write_all(&reporte)?;
port.flush()?;

    // Leer respuesta de la máquina fiscal (ej. ACK 0x06 / NAK 0x15)
    let mut buffer = [0u8; 256];
    let respuesta = match port.read(&mut buffer) {
        Ok(n) => {
            println!("Respuesta ({} bytes): {:02X?}", n, &buffer[..n]);
            buffer[..n].to_vec()
        }
        Err(ref e) if e.kind() == std::io::ErrorKind::TimedOut => {
            println!("Tiempo de espera agotado sin respuesta del dispositivo.");
            Vec::new()
        }
        Err(e) => return Err(e.into()),
    };

    Ok(respuesta)
    
}

async fn enviar_reporte(Json(payload): Json<ReporteRequest>) -> (StatusCode, Json<Mensaje>) {
    println!("POST /sendReporte recibido: {:?}", payload);

    let resultado = tokio::task::spawn_blocking(move || reporte(&payload.tipo)).await;

    match resultado {
        Ok(Ok(bytes)) => (
            StatusCode::OK,
            Json(Mensaje {
                estado: "ok".to_string(),
                mensaje: format!("Reporte enviado. Respuesta ({} bytes): {:02X?}", bytes.len(), bytes),
            }),
        ),
        Ok(Err(e)) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(Mensaje {
                estado: "error".to_string(),
                mensaje: format!("Error en puerto serial: {}", e),
            }),
        ),
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(Mensaje {
                estado: "error".to_string(),
                mensaje: format!("Error interno al ejecutar tarea: {}", e),
            }),
        ),
    }
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(|| async { "¡Servicio web activo!" }))
        .route("/sendReporte", post(enviar_reporte));
    
    
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3500")
        .await
        .unwrap();

    println!("Escuchando en http://0.0.0.0:3500");
    axum::serve(listener, app).await.unwrap();
 
}




    // 1. Definir las rutas de la aplicación
   /* 




    // 2. Configurar la dirección y puerto (0.0.0.0:3000)
    

    // 3. Levantar el servidor TCP y servir la app
    */




/*async fn get_metodo() -> Json<Mensaje> {
    let respuesta = Mensaje {
        estado: "ok".to_string(),
        mensaje: "Este es un método GET".to_string(),
    };
    Json(respuesta)
}*/



/*// Controlador que devuelve texto plano
async fn raiz() -> &'static str {
    "¡Servicio web en Rust funcionando!"
}

// Controlador que devuelve JSON automáticamente
async fn saludo_json() -> Json<Mensaje> {
    let respuesta = Mensaje {
        estado: "ok".to_string(),
        mensaje: "Hola desde Axum".to_string(),
    };
    Json(respuesta)
}*/