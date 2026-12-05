use std::time::Duration;

pub(crate) const TIEMPO_A_UN_CONTIGUO: Duration = Duration::from_secs(10 * 60);

#[derive(Debug, PartialEq)]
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_codigo_postal_mal_escrito_da_error() {
        for (codigo, motivo) in [
            ("1807", "tiene cuatro cifras"),
            ("180071", "tiene seis cifras"),
            ("18O07", "lleva una O en vez de un cero"),
        ] {
            assert_eq!(
                CodigoPostal::new(codigo.to_string()).err(),
                Some(ErrorCodigoPostal::MalEscrito),
                "{codigo} {motivo}"
            );
        }
    }
}
