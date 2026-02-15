use interoptopus::{ffi_function, ffi_type, function, Inventory, InventoryBuilder};
use nucleus::Calculator;

#[ffi_type(opaque, namespace = "Earth")]
pub struct CalculatorHandle {
    inner: Calculator,
}

#[ffi_function]
#[no_mangle]
pub extern "C" fn calculator_new() -> *mut CalculatorHandle {
    let calc = Calculator::new();
    Box::into_raw(Box::new(CalculatorHandle { inner: calc }))
}

#[ffi_function]
#[no_mangle]
pub extern "C" fn calculator_free(handle: *mut CalculatorHandle) {
    if !handle.is_null() {
        unsafe {
            drop(Box::from_raw(handle));
        }
    }
}

#[ffi_function]
#[no_mangle]
pub extern "C" fn calculator_add(
    handle: *mut CalculatorHandle,
    value: f64,
    result: &mut f64,
) -> u32 {
    let handle = unsafe {
        if handle.is_null() {
            return 1; // Error code for null pointer
        }
        &mut *handle
    };

    match handle.inner.add(value) {
        Ok(v) => {
            *result = v;
            0
        }
        Err(_) => 2, // Error code for calculation error
    }
}

#[ffi_function]
#[no_mangle]
pub extern "C" fn calculator_multiply(
    handle: *mut CalculatorHandle,
    value: f64,
    result: &mut f64,
) -> u32 {
    let handle = unsafe {
        if handle.is_null() {
            return 1;
        }
        &mut *handle
    };

    match handle.inner.multiply(value) {
        Ok(v) => {
            *result = v;
            0
        }
        Err(_) => 2,
    }
}

#[ffi_function]
#[no_mangle]
pub extern "C" fn calculator_reset(handle: *mut CalculatorHandle) -> u32 {
    let handle = unsafe {
        if handle.is_null() {
            return 1;
        }
        &mut *handle
    };

    handle.inner.reset();
    0
}

#[ffi_function]
#[no_mangle]
pub extern "C" fn calculator_get_value(handle: *mut CalculatorHandle, result: &mut f64) -> u32 {
    let handle = unsafe {
        if handle.is_null() {
            return 1;
        }
        &mut *handle
    };

    *result = handle.inner.get_value();
    0
}

/// Returns the library inventory for Interoptopus.
pub fn my_inventory() -> Inventory {
    InventoryBuilder::new()
        .register(function!(calculator_new))
        .register(function!(calculator_free))
        .register(function!(calculator_add))
        .register(function!(calculator_multiply))
        .register(function!(calculator_reset))
        .register(function!(calculator_get_value))
        .inventory()
}
