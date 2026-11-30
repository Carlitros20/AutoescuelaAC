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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_codigo_postal_de_cinco_cifras_es_valido() {
        assert!(
            CodigoPostal::new("18007".to_string()).is_ok(),
            "18007 tiene cinco cifras"
        );
    }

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
