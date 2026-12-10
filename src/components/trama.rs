

pub struct Trama {
    
    x: String,
    stx: u8,
    etx: u8,
    lrc: u8,

}


impl Trama {
    pub fn new(x: String, stx: u8, etx: u8, lrc: u8) -> Self {
        Trama {
            x,
            stx,
            etx,
            lrc,
        }
    }


    pub fn get_x(&self) -> &String {
        &self.x
    }

    pub fn get_stx(&self) -> u8 {
        self.stx
    }

    pub fn get_etx(&self) -> u8 {
        self.etx
    }

    pub fn get_lrc(&self) -> u8 {
        self.lrc
    }

}
