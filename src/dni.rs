#[derive(Debug, PartialEq)]
pub enum ErrorDni {
    MalEscrito,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]

pub struct Dni {
    numero: u32,
    letra: char,
}

impl Dni {
    pub(crate) fn new(numero: u32, letra: char) -> Self {
        Dni { numero, letra }
    }

    pub(crate) fn privatizado(texto: &str) -> Result<Self, ErrorDni> {
        let caracteres = texto.as_bytes();
        let bien_escrito = caracteres.len() == 9
            && caracteres[..2].iter().all(u8::is_ascii_digit)
            && caracteres[2..8].iter().all(|&caracter| caracter == b'*')
            && caracteres[8].is_ascii_uppercase();
        if !bien_escrito {
            return Err(ErrorDni::MalEscrito);
        }
        let numero = texto[..2].parse().expect("tiene dos cifras");
        Ok(Dni::new(numero, char::from(caracteres[8])))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_dni_privatizado_conserva_las_dos_primeras_cifras_y_la_letra() {
        assert_eq!(
            Dni::privatizado("52******H"),
            Ok(Dni::new(52, 'H')),
            "52******H debería quedarse con las cifras 52 y la letra H"
        );
    }

    #[test]
    fn un_dni_privatizado_mal_escrito_da_error() {
        for (texto, motivo) in [
            ("52*******", "no tiene letra"),
            ("5*******H", "solo tiene una cifra"),
            ("52*****H", "le falta un asterisco"),
            ("5A******H", "tiene una letra en lugar de una cifra"),
            ("52******h", "tiene la letra en minúscula"),
            ("12345678Z", "no está privatizado"),
        ] {
            assert_eq!(
                Dni::privatizado(texto),
                Err(ErrorDni::MalEscrito),
                "{texto} {motivo}"
            );
        }
    }
}
