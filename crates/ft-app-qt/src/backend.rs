//! Qt/QML backend bridge.
//!
//! The QML layer owns presentation only; all state lives in `ft-app-core` and
//! is reached through this QObject.

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(QString, status)]
        type Backend = super::BackendRust;

        #[qinvokable]
        fn ping(self: &Backend) -> QString;
    }
}

#[derive(Default)]
pub struct BackendRust {
    status: cxx_qt_lib::QString,
}

impl qobject::Backend {
    fn ping(&self) -> cxx_qt_lib::QString {
        cxx_qt_lib::QString::from("pong")
    }
}
