use logforth::Logger;
use logforth::append::Append;
use logforth::context::Context;
use logforth::error::Error;
use logforth::layout::{Layout, PlainTextLayout};
use logforth::record::Record;
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug, Default)]
pub(crate) struct RegistroCapturado {
    texto: Arc<Mutex<Vec<u8>>>,
}

impl RegistroCapturado {
    pub(crate) fn logger(&self) -> Logger {
        logforth::builder().append(self.clone()).build()
    }

    pub(crate) fn texto(&self) -> String {
        String::from_utf8(self.texto.lock().unwrap().clone()).unwrap()
    }
}

impl Append for RegistroCapturado {
    fn append(&self, mensaje: &Record, contexto: &dyn Context) -> Result<(), Error> {
        let mut texto = self.texto.lock().unwrap();
        PlainTextLayout::new().format(mensaje, contexto, &mut texto)?;
        texto.push(b'\n');
        Ok(())
    }
}
