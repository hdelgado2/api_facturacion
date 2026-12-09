
mod components; // <-- Te falta esta línea
use components::trama::Trama; // <-- Te falta esta línea
use components::emitir_reporte::emitir_reporte; // <-- Te falta esta línea

fn main() {
    
   // let trama = Trama::new(String::from("I0X"), String::from("0x02"), String::from("0x03"), String::from("0x22"));

   // print!("X: {}", trama.get_x());
   emitir_reporte();

}
