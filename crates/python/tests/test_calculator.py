from earth_py import Calculator
import pytest

def test_calculator_logging(caplog):
    import logging
    # Set levels on root and specific logger
    logging.getLogger().setLevel(logging.INFO)
    logging.getLogger("nucleus").setLevel(logging.INFO)
    
    with caplog.at_level(logging.INFO, logger="nucleus"):
        calc = Calculator()
        calc.add(5.0)
    
    # Check records instead of text for better reliability
    assert any("Adding 5 to 0" in record.message for record in caplog.records)

def test_calculator_basic():
    calc = Calculator()
    assert calc.value == 0.0
    calc.add(10.0)
    assert calc.value == 10.0
    calc.multiply(2.0)
    assert calc.value == 20.0
    calc.reset()
    assert calc.value == 0.0

def test_calculator_json():
    calc = Calculator()
    calc.add(42.0)
    json_str = calc.to_json()
    assert "42.0" in json_str
    
    calc2 = Calculator.from_json(json_str)
    assert calc2.value == 42.0

def test_calculator_repr():
    calc = Calculator()
    calc.add(5.5)
    assert repr(calc) == "Calculator(value=5.5)"

@pytest.mark.asyncio
async def test_calculator_async():
    calc = Calculator()
    res = await calc.add_async(10.0)
    assert res == 10.0
    assert calc.value == 10.0
    assert calc.value == 10.0
