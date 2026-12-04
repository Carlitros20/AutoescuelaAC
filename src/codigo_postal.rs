use std::time::Duration;

const TIEMPO_A_UN_CONTIGUO: Duration = Duration::from_secs(10 * 60);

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

    pub(crate) fn es_contiguo_a(&self, otro: &CodigoPostal) -> bool {
        let este: u32 = self.codigo.parse().expect("tiene cinco cifras");
        let otro: u32 = otro.codigo.parse().expect("tiene cinco cifras");
        este.abs_diff(otro) == 1
    }

    pub(crate) fn tiempo_hasta(&self, destino: &CodigoPostal) -> Option<Duration> {
        if self.codigo == destino.codigo {
            Some(Duration::ZERO)
        } else if self.es_contiguo_a(destino) {
            Some(TIEMPO_A_UN_CONTIGUO)
        } else {
            None
        }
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

    fn codigo_postal(codigo: &str) -> CodigoPostal {
        CodigoPostal::new(codigo.to_string()).unwrap()
    }

    #[test]
    fn en_el_mismo_codigo_postal_no_hay_que_desplazarse() {
        assert_eq!(
            codigo_postal("18007").tiempo_hasta(&codigo_postal("18007")),
            Some(Duration::ZERO),
            "el coche y el alumno están en el mismo código postal"
        );
    }

    #[test]
    fn a_un_codigo_postal_contiguo_se_tardan_10_minutos() {
        for contiguo in ["18006", "18008"] {
            assert_eq!(
                codigo_postal("18007").tiempo_hasta(&codigo_postal(contiguo)),
                Some(Duration::from_secs(10 * 60)),
                "{contiguo} se diferencia en 1 de 18007, así que es contiguo"
            );
        }
    }

    #[test]
    fn a_un_codigo_postal_que_no_es_contiguo_no_se_llega() {
        assert_eq!(
            codigo_postal("18007").tiempo_hasta(&codigo_postal("18009")),
            None,
            "18009 se diferencia en 2 de 18007, así que no es contiguo"
        );
    }
}
