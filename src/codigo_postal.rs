pub struct CodigoPostal {
    codigo: String,
}

impl CodigoPostal {
    pub(crate) fn new(codigo: String) -> Self {
        CodigoPostal { codigo }
    }
}
