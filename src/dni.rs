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
        let bien_escrito = caracteres.len() == 9
            && caracteres[..2].iter().all(u8::is_ascii_digit)
            && caracteres[2..8].iter().all(|&caracter| caracter == b'*')
            && caracteres[8].is_ascii_uppercase();
        if !bien_escrito {
            return None;
        }
        let numero = texto[..2].parse().expect("tiene dos cifras");
        Some(Dni::new(numero, char::from(caracteres[8])))
    }
}
