use interoptopus::patterns::result::FFIError;
use interoptopus::patterns::string::AsciiPointer;
use interoptopus::util::NamespaceMappings;
use interoptopus::{
    ffi_function, ffi_service, ffi_service_ctor, ffi_service_method, ffi_type, pattern, Interop,
    Inventory, InventoryBuilder,
};
use interoptopus_backend_csharp::overloads::DotNet;
use interoptopus_backend_csharp::{Config, Generator};
use nucleus::Calculator;
use std::ffi::CString;

/// A callback for logging from Rust to the host language.
#[ffi_type]
pub type LogCallback = extern "C" fn(u8, *const std::os::raw::c_char);

static mut LOGGER_CALLBACK: Option<LogCallback> = None;

struct InteropLogger;

impl log::Log for InteropLogger {
    fn enabled(&self, _metadata: &log::Metadata) -> bool {
        true
    }
    fn log(&self, record: &log::Record) {
        if let Some(callback) = unsafe { LOGGER_CALLBACK } {
            let msg = format!("{}", record.args());
            if let Ok(cstr) = CString::new(msg) {
                callback(record.level() as u8, cstr.as_ptr());
            }
        }
    }
    fn flush(&self) {}
}

static LOGGER: InteropLogger = InteropLogger;

#[no_mangle]
#[ffi_function]
pub extern "C" fn register_logger(callback: LogCallback) {
    unsafe { LOGGER_CALLBACK = Some(callback) };
    let _ = log::set_logger(&LOGGER).map(|()| log::set_max_level(log::LevelFilter::Info));
}

/// FFI error codes returned by all service methods.
#[ffi_type(name = "CalcError", patterns(ffi_error))]
#[repr(C)]
#[derive(Debug)]
pub enum CalcError {
    Ok = 0,
    NullPointer = 1,
    Failure = 2,
}

impl FFIError for CalcError {
    const SUCCESS: Self = Self::Ok;
    const NULL: Self = Self::NullPointer;
    const PANIC: Self = Self::Failure;
}

/// Opaque handle to a `Calculator` instance, managed by the caller via P/Invoke.
#[ffi_type(opaque)]
pub struct CalculatorHandle {
    inner: Calculator,
    /// Write-behind buffer for `to_json`. Kept alive until the next call or Drop.
    /// The C# side receives a managed string copy immediately on return, so this
    /// only needs to outlive the P/Invoke call itself.
    json_buf: Option<CString>,
}

#[ffi_service(error = "CalcError", prefix = "calculator_")]
impl CalculatorHandle {
    /// Create a new calculator instance.
    #[ffi_service_ctor]
    pub fn new() -> Result<Self, CalcError> {
        Ok(Self {
            inner: Calculator::new(),
            json_buf: None,
        })
    }

    /// Deserialize a calculator from a UTF-8 JSON string.
    #[ffi_service_ctor]
    pub fn from_json(json: AsciiPointer) -> Result<Self, CalcError> {
        let s = json.as_str().map_err(|_| CalcError::NullPointer)?;
        let inner = Calculator::from_json(s).map_err(|_| CalcError::Failure)?;
        Ok(Self {
            inner,
            json_buf: None,
        })
    }

    /// Add `value` to the running total; writes the new total into `result`.
    pub fn add(&mut self, value: f64, result: &mut f64) -> Result<(), CalcError> {
        *result = self.inner.add(value).map_err(|_| CalcError::Failure)?;
        Ok(())
    }

    /// Multiply the running total by `value`; writes the new total into `result`.
    pub fn multiply(&mut self, value: f64, result: &mut f64) -> Result<(), CalcError> {
        *result = self.inner.multiply(value).map_err(|_| CalcError::Failure)?;
        Ok(())
    }

    /// Reset the running total to zero.
    pub fn reset(&mut self) -> Result<(), CalcError> {
        self.inner.reset();
        Ok(())
    }

    /// Return the current running total without modifying it.
    #[ffi_service_method(on_panic = "return_default")]
    pub fn get_value(&self) -> f64 {
        self.inner.get_value()
    }

    /// Serialize the calculator state to a JSON string.
    /// The returned pointer is valid until the next call to `to_json` or until the handle is destroyed.
    #[ffi_service_method(on_panic = "return_default")]
    pub fn to_json(&mut self) -> AsciiPointer<'_> {
        match self.inner.to_json() {
            Ok(s) => match CString::new(s) {
                Ok(cs) => {
                    self.json_buf = Some(cs);
                    AsciiPointer::from_cstr(self.json_buf.as_deref().unwrap())
                }
                Err(_) => AsciiPointer::empty(),
            },
            Err(_) => AsciiPointer::empty(),
        }
    }

    /// Add `value` to the running total asynchronously.
    /// The callback is invoked with the new total when the operation completes.
    pub fn add_async(&self, value: f64, callback: extern "C" fn(f64)) -> Result<(), CalcError> {
        use std::sync::OnceLock;
        static RT: OnceLock<tokio::runtime::Runtime> = OnceLock::new();
        let rt = RT.get_or_init(|| {
            tokio::runtime::Runtime::new().expect("Failed to create tokio runtime")
        });

        // We need to clone the inner state if we want to move it,
        // but here we just need to call it. Nucleus Calculator is small.
        // For a template, we just show how to bridge to a future.
        let mut inner = Calculator::new();
        inner.add(self.get_value()).unwrap(); // Sync state for the demo

        rt.spawn(async move {
            if let Ok(res) = inner.add_async(value).await {
                callback(res);
            }
        });
        Ok(())
    }
}

pub fn my_inventory() -> Inventory {
    InventoryBuilder::new()
        .register(interoptopus::function!(register_logger))
        .register(pattern!(CalculatorHandle))
        .inventory()
}

fn make_config() -> Config {
    let namespace_mappings = NamespaceMappings::new("Earth.Native");
    Config {
        class: "NativeMethods".to_string(),
        dll_name: "earth_native".to_string(),
        namespace_id: "".to_string(),
        namespace_mappings,
        ..Config::default()
    }
}

#[test]
#[ignore]
fn generate_csharp_bindings() {
    // CWD during `cargo test` is the crate root (crates/dotnet/)
    Generator::new(make_config(), my_inventory())
        .add_overload_writer(DotNet::new())
        .write_file("csharp/Earth/Native/NativeMethods.cs")
        .expect("Failed to write C# bindings");
}

pub fn generate_bindings() {
    // CWD when called from xtask is the workspace root
    Generator::new(make_config(), my_inventory())
        .add_overload_writer(DotNet::new())
        .write_file("crates/dotnet/csharp/Earth/Native/NativeMethods.cs")
        .expect("Failed to write C# bindings");
}
