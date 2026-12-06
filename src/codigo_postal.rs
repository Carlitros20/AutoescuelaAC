use std::time::Duration;

const CIFRAS: usize = 5;
pub(crate) const TIEMPO_A_UN_CONTIGUO: Duration = Duration::from_secs(10 * 60);

pub struct CodigoPostal {
    codigo: u32,
}

impl CodigoPostal {
    pub(crate) fn new(codigo: &str) -> Option<Self> {
        if codigo.len() != CIFRAS || !codigo.bytes().all(|caracter| caracter.is_ascii_digit()) {
            return None;
        }
        Some(CodigoPostal {
            codigo: codigo.parse().ok()?,
        })
    }

    pub(crate) fn tiempo_hasta(&self, destino: &CodigoPostal) -> Option<Duration> {
        match self.codigo.abs_diff(destino.codigo) {
            0 => Some(Duration::ZERO),
            1 => Some(TIEMPO_A_UN_CONTIGUO),
            _ => None,
        }
    }
}
