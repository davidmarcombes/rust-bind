from earth_py import Calculator

calc = Calculator()
print(calc.add(10))      # 10.0
print(calc.multiply(2))  # 20.0
print(calc.value)        # 20.0
calc.reset()
print(calc.value)        # 0.0