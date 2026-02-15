use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Core errors for the nucleus library.
#[derive(Error, Debug, Serialize, Deserialize)]
pub enum CoreError {
    /// An error occurred during a calculation (e.g., overflow or invalid input).
    #[error("Calculation error")]
    CalculationError,
    /// A null pointer was encountered where it wasn't expected.
    #[error("Null pointer received")]
    NullPointer,
    /// Failed to serialize the calculator state to JSON.
    #[error("Serialization error")]
    SerializationError,
    /// Failed to deserialize the calculator state from JSON.
    #[error("Deserialization error")]
    DeserializationError,
}

/// A simple accumulator-based calculator.
///
/// This provides basic arithmetic operations and state persistence via JSON.
#[derive(Default, Serialize, Deserialize)]
pub struct Calculator {
    value: f64,
}

impl Calculator {
    /// Create a new, zeroed calculator.
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a value to the current total.
    ///
    /// Returns the new total.
    pub fn add(&mut self, val: f64) -> Result<f64, CoreError> {
        log::info!("Adding {} to {}", val, self.value);
        self.value += val;
        Ok(self.value)
    }

    /// Add a value to the current total asynchronously.
    ///
    /// This simulates a long-running operation.
    pub async fn add_async(&mut self, val: f64) -> Result<f64, CoreError> {
        log::info!("Async adding {} to {}", val, self.value);
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
        self.add(val)
    }

    /// Multiply the current total by a value.
    ///
    /// Returns the new total.
    pub fn multiply(&mut self, val: f64) -> Result<f64, CoreError> {
        log::info!("Multiplying {} by {}", self.value, val);
        self.value *= val;
        Ok(self.value)
    }

    /// Reset the calculator to zero.
    pub fn reset(&mut self) {
        self.value = 0.0;
    }

    /// Get the current total.
    pub fn get_value(&self) -> f64 {
        self.value
    }

    /// Serialize the current state to a JSON string.
    pub fn to_json(&self) -> Result<String, CoreError> {
        serde_json::to_string(self).map_err(|_| CoreError::SerializationError)
    }

    /// Create a new calculator from a JSON string.
    pub fn from_json(s: &str) -> Result<Self, CoreError> {
        serde_json::from_str(s).map_err(|_| CoreError::DeserializationError)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculator() {
        let mut calc = Calculator::new();
        assert_eq!(calc.add(10.0).unwrap(), 10.0);
        assert_eq!(calc.multiply(2.0).unwrap(), 20.0);
        assert_eq!(calc.get_value(), 20.0);
        calc.reset();
        assert_eq!(calc.get_value(), 0.0);
    }

    #[test]
    fn test_serialization_roundtrip() {
        let mut calc = Calculator::new();
        calc.add(42.0).unwrap();
        let json = calc.to_json().unwrap();
        let restored = Calculator::from_json(&json).unwrap();
        assert_eq!(restored.get_value(), 42.0);
    }
}
