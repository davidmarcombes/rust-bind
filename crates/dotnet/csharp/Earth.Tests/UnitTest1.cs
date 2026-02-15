using Earth.Native;

namespace Earth.Tests;

public class CalculatorTests : IDisposable
{
    private readonly CalculatorHandle _calc = CalculatorHandle.New();

    public void Dispose() => _calc.Dispose();

    [Fact]
    public void Add_AccumulatesValue()
    {
        _calc.Add(10.0, out var result);
        Assert.Equal(10.0, result);
    }

    [Fact]
    public void Add_MultipleValues_Accumulates()
    {
        _calc.Add(3.0, out _);
        _calc.Add(7.0, out var result);
        Assert.Equal(10.0, result);
    }

    [Fact]
    public void Multiply_ScalesCurrentValue()
    {
        _calc.Add(5.0, out _);
        _calc.Multiply(4.0, out var result);
        Assert.Equal(20.0, result);
    }

    [Fact]
    public void GetValue_ReturnsCurrentValue()
    {
        _calc.Add(42.0, out _);
        Assert.Equal(42.0, _calc.GetValue());
    }

    [Fact]
    public void Reset_ClearsValue()
    {
        _calc.Add(99.0, out _);
        _calc.Reset();
        Assert.Equal(0.0, _calc.GetValue());
    }

    [Fact]
    public void ToJson_ContainsCurrentValue()
    {
        _calc.Add(42.0, out _);
        Assert.Contains("42", _calc.ToJson());
    }

    [Fact]
    public void FromJson_RestoresState()
    {
        _calc.Add(99.0, out _);
        using var calc2 = CalculatorHandle.FromJson(_calc.ToJson());
        Assert.Equal(99.0, calc2.GetValue());
    }

    [Fact]
    public async Task AddAsync_AccumulatesValue()
    {
        var result = await _calc.AddAsync(10.0);
        Assert.Equal(10.0, result);
    }

    [Fact]
    public void RegisterLogger_ReceivesMessages()
    {
        string? receivedMsg = null;
        CalculatorHandle.RegisterLogger((level, msg) => {
            receivedMsg = msg;
        });

        _calc.Add(10.0, out _);
        
        Assert.NotNull(receivedMsg);
        Assert.Contains("Adding 10", receivedMsg);
    }
}
