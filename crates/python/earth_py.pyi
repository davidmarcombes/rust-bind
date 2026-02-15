class Calculator:
    """A simple accumulator-based calculator powered by Rust."""

    def __init__(self) -> None:
        """Create a new, zeroed calculator."""
        ...

    def add(self, value: float) -> float:
        """Add a value to the current total and return the new total."""
        ...

    async def add_async(self, value: float) -> float:
        """Add a value to the current total asynchronously and return the new total."""
        ...

    def multiply(self, value: float) -> float:
        """Multiply the current total by a value and return the new total."""
        ...

    def reset(self) -> None:
        """Reset the calculator to zero."""
        ...

    @property
    def value(self) -> float:
        """Get the current total."""
        ...

    def to_json(self) -> str:
        """Serialize the current state to a JSON string."""
        ...

    @staticmethod
    def from_json(json_str: str) -> "Calculator":
        """Create a new calculator from a JSON string."""
        ...

    def __repr__(self) -> str:
        ...

__version__: str
