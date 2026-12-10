/// Convierte un slice de bytes a su representación hexadecimal en mayúsculas separada por espacios.
pub fn bytes_to_hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|byte| format!("{:02X}", byte))
        .collect::<Vec<String>>()
        .join(" ") // Puedes usar "" si no quieres espacios entre bytes
}

/// Convierte texto ASCII/UTF-8 a hexadecimal byte a byte.
pub fn convert_to_hex(texto: &str) -> String {
    bytes_to_hex(texto.as_bytes())
}

/// Convierte un único byte (`u8`) a hexadecimal de dos dígitos (por ejemplo `0x02` -> `"02"`).
pub fn byte_to_hex(byte: u8) -> String {
    bytes_to_hex(&[byte])
}