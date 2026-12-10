/*use axum::{
    routing::get,
    Json, Router,
};*/
/*use serde::Serialize;
use std::net::SocketAddr;
use std::cmp::Reverse;
use std::collections::BinaryHeap;// Estructura para responder en formato JSON
*/
mod components;
mod convert;

use std::io::{Read, Write};
use std::time::Duration;



/*#[derive(Serialize)]
struct Mensaje {
    estado: String,
    mensaje: String,
}*/


fn main() -> serialport::Result<()>{

    let port_name = "/dev/ttyS24";
    let baud_rate = 9600;

    let mut port = serialport::new(port_name, baud_rate)
        .timeout(Duration::from_millis(1000))
        .open()?;
  
    let reporte: Vec<u8> = components::emitir_reporte::emitir_reporte("I0X", 0x02, 0x03).into_bytes();

      port.write_all(&reporte).unwrap();




    Ok(())
 
}




    // 1. Definir las rutas de la aplicación
   /* let app = Router::new()
        .route("/", get(raiz))
        .route("/api/saludo", get(saludo_json))
        .route("/api/metodo", get(get_metodo));




    // 2. Configurar la dirección y puerto (0.0.0.0:3000)
    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    println!("Servidor escuchando en http://{}", addr);

    // 3. Levantar el servidor TCP y servir la app
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();*/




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