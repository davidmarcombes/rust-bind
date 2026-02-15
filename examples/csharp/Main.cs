using Earth.Native;

using var calc = CalculatorHandle.New();

calc.Add(10.0, out var result);
Console.WriteLine(result);  // 10.0

calc.Multiply(2.0, out result);
Console.WriteLine(result);  // 20.0

calc.Reset();
Console.WriteLine(calc.GetValue());  // 0.0
