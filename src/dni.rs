const CIFRAS_VISIBLES: usize = 2;
const ASTERISCOS: usize = 6;
const POSICION_LETRA: usize = CIFRAS_VISIBLES + ASTERISCOS;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]

pub struct Dni {
    numero: u32,
    letra: char,
}

impl Dni {
    pub(crate) fn new(numero: u32, letra: char) -> Self {
        Dni { numero, letra }
    }

    pub(crate) fn privatizado(texto: &str) -> Option<Self> {
        let caracteres = texto.as_bytes();
        let bien_escrito = caracteres.len() == POSICION_LETRA + 1
            && caracteres[..CIFRAS_VISIBLES].iter().all(u8::is_ascii_digit)
            && caracteres[CIFRAS_VISIBLES..POSICION_LETRA]
                .iter()
                .all(|&caracter| caracter == b'*')
            && caracteres[POSICION_LETRA].is_ascii_uppercase();
        if !bien_escrito {
            return None;
        }
        let numero = texto[..CIFRAS_VISIBLES].parse().expect("son cifras");
        Some(Dni::new(numero, char::from(caracteres[POSICION_LETRA])))
    }
}
