use std::time::Duration;

pub(crate) const TIEMPO_A_UN_CONTIGUO: Duration = Duration::from_secs(10 * 60);

#[derive(Debug)]
pub enum ErrorCodigoPostal {
    MalEscrito,
}

pub struct CodigoPostal {
    codigo: String,
}

impl CodigoPostal {
    pub(crate) fn new(codigo: String) -> Result<Self, ErrorCodigoPostal> {
        if codigo.len() != 5 || !codigo.bytes().all(|caracter| caracter.is_ascii_digit()) {
            return Err(ErrorCodigoPostal::MalEscrito);
        }
        Ok(CodigoPostal { codigo })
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
