using System.Runtime.InteropServices;

namespace Earth.Native;

public partial class CalculatorHandle
{
    static CalculatorHandle()
    {
        NativeLibraryLoader.Initialize();
    }

    /// <summary>
    /// Registers a logger to receive messages from the Rust core.
    /// </summary>
    public static void RegisterLogger(Action<byte, string> logAction)
    {
        NativeMethods.register_logger((byte level, ref sbyte msgPtr) => {
            // Unsafe byte pointer to string conversion
            unsafe {
                fixed (sbyte* ptr = &msgPtr) {
                    string msg = Marshal.PtrToStringAnsi((IntPtr)ptr) ?? "";
                    logAction(level, msg);
                }
            }
        });
    }

    /// <summary>
    /// Add a value asynchronously using Task-based async/await.
    /// </summary>
    public System.Threading.Tasks.Task<double> AddAsync(double value)
    {
        var tcs = new System.Threading.Tasks.TaskCompletionSource<double>();
        
        NativeMethods.calculator_add_async_checked(Context, value, (result) => {
            tcs.TrySetResult(result);
        });

        return tcs.Task;
    }
}
