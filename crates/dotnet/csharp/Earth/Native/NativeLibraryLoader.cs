using System;
using System.IO;
using System.Runtime.InteropServices;

namespace Earth.Native
{
    internal static class NativeLibraryLoader
    {
        public const string LibraryName = "earth_native";

        static NativeLibraryLoader()
        {
            NativeLibrary.SetDllImportResolver(typeof(NativeLibraryLoader).Assembly, ResolveLibrary);
        }

        private static IntPtr ResolveLibrary(string libraryName, System.Reflection.Assembly assembly, DllImportSearchPath? searchPath)
        {
            if (libraryName != LibraryName)
            {
                return IntPtr.Zero;
            }

            string extension = "";
            if (RuntimeInformation.IsOSPlatform(OSPlatform.Windows))
            {
                extension = ".dll";
            }
            else if (RuntimeInformation.IsOSPlatform(OSPlatform.Linux))
            {
                extension = ".so";
            }
            else if (RuntimeInformation.IsOSPlatform(OSPlatform.OSX))
            {
                extension = ".dylib";
            }

            // Architecture-specific subdirectories (optional but good practice for SOTA)
            string arch = RuntimeInformation.ProcessArchitecture.ToString().ToLowerInvariant();
            
            // 1. Try assembly directory (development / flat layout)
            string assemblyDir = Path.GetDirectoryName(assembly.Location) ?? AppContext.BaseDirectory;
            string prefix = (RuntimeInformation.IsOSPlatform(OSPlatform.Windows)) ? "" : "lib";
            string probePath = Path.Combine(assemblyDir, $"{prefix}{libraryName}{extension}");
            if (File.Exists(probePath)) return NativeLibrary.Load(probePath);

            // 2. Try runtimes/{platform}-{arch}/native/ (NuGet layout)
            string platform = RuntimeInformation.IsOSPlatform(OSPlatform.Windows) ? "win" :
                             RuntimeInformation.IsOSPlatform(OSPlatform.Linux) ? "linux" : "osx";
            
            probePath = Path.Combine(assemblyDir, "runtimes", $"{platform}-{arch}", "native", $"{prefix}{libraryName}{extension}");
            if (File.Exists(probePath)) return NativeLibrary.Load(probePath);

            // 3. Last ditch: let the OS find it
            return NativeLibrary.Load(libraryName);
        }

        /// <summary>
        /// Call this once to ensure resolvers are registered.
        /// </summary>
        public static void Initialize() { }
    }
}
