use crate::codigo_postal::CodigoPostal;

pub struct Alumno {
    nombre: String,
    direccion: CodigoPostal,
}

impl Alumno {
    pub(crate) fn new(nombre: String, direccion: CodigoPostal) -> Self {
        Alumno { nombre, direccion }
    }
}
