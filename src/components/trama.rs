

pub struct Trama {
    
    x: String,
    stx: String,
    etx: String,
    lrc: String,

}


impl Trama {
    pub fn new(x: String, stx: String, etx: String, lrc: String) -> Self {
        Trama {
            x: x,
            stx: stx,
            etx: etx,
            lrc: lrc,
        }
    }


    pub fn get_x(&self) -> &String {
        &self.x
    }

    pub fn get_stx(&self) -> &String {
        &self.stx
    }

    pub fn get_etx(&self) -> &String {
        &self.etx
    }

    pub fn get_lrc(&self) -> &String {
        &self.lrc
    }

}
