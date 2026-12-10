
use super::trama::Trama;
use crate::convert::hex::bytes_to_hex;

/// Calcula el LRC haciendo XOR de todos los bytes de `reporte` y del byte `fin` (ETX), sin incluir STX.
pub fn calcular_lrc(reporte: &str, fin: u8) -> u8 {
    reporte
        .as_bytes()
        .iter()
        .fold(0u8, |lrc, &byte| lrc ^ byte)
        ^ fin
}

pub fn emitir_reporte(reporte: &str, inicio: u8, fin: u8) -> String { 
    let lrc = calcular_lrc(reporte, fin);
    let trama = Trama::new(reporte.to_string(), inicio, fin, lrc);

    let mut crear_trama: Vec<u8> = Vec::with_capacity(3 + trama.get_x().len());
    crear_trama.push(trama.get_stx());
    crear_trama.extend_from_slice(trama.get_x().as_bytes());
    crear_trama.push(trama.get_etx());
    crear_trama.push(trama.get_lrc());

    //println!("Trama en bytes: {:?}", crear_trama);
    

    bytes_to_hex(&crear_trama)
    
    
}

