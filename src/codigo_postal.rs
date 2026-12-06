use std::time::Duration;

pub(crate) const TIEMPO_A_UN_CONTIGUO: Duration = Duration::from_secs(10 * 60);

pub struct CodigoPostal {
    codigo: String,
}

impl CodigoPostal {
    pub(crate) fn new(codigo: String) -> Option<Self> {
        if codigo.len() != 5 || !codigo.bytes().all(|caracter| caracter.is_ascii_digit()) {
            return None;
        }
        Some(CodigoPostal { codigo })
    }

    pub(crate) fn tiempo_hasta(&self, destino: &CodigoPostal) -> Option<Duration> {
        let origen: u32 = self.codigo.parse().expect("tiene cinco cifras");
        let destino: u32 = destino.codigo.parse().expect("tiene cinco cifras");
        match origen.abs_diff(destino) {
            0 => Some(Duration::ZERO),
            1 => Some(TIEMPO_A_UN_CONTIGUO),
            _ => None,
        }
    }
}
