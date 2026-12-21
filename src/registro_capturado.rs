use slog::{Discard, Drain, KV, Key, Level, Logger, Never, OwnedKVList, Record, Serializer, o};
use std::fmt::Arguments;
use std::sync::{Arc, Mutex};

pub(crate) fn registro_que_no_escribe() -> Logger {
    Logger::root(Discard, o!())
}

#[derive(Clone, Default)]
pub(crate) struct RegistroCapturado {
    lineas: Arc<Mutex<Vec<String>>>,
}

impl RegistroCapturado {
    pub(crate) fn logger(&self) -> Logger {
        Logger::root(self.clone().filter_level(Level::Info).fuse(), o!())
    }

    pub(crate) fn texto(&self) -> String {
        self.lineas.lock().unwrap().join("\n")
    }
}

impl Drain for RegistroCapturado {
    type Ok = ();
    type Err = Never;

    fn log(&self, record: &Record, _: &OwnedKVList) -> Result<(), Never> {
        let mut linea = format!("{} {}", record.level().as_short_str(), record.msg());
        let _ = record.kv().serialize(record, &mut Campos(&mut linea));
        self.lineas.lock().unwrap().push(linea);
        Ok(())
    }
}

struct Campos<'a>(&'a mut String);

impl Serializer for Campos<'_> {
    fn emit_arguments(&mut self, clave: Key, valor: &Arguments) -> slog::Result {
        self.0.push_str(&format!(" {clave}={valor}"));
        Ok(())
    }
}
