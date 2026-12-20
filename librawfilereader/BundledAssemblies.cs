using System;
using System.Collections.Generic;
using System.Globalization;
using System.Reflection;
using System.Runtime.CompilerServices;
using System.Runtime.Loader;

namespace librawfilereader
{
    /// <summary>
    /// Serves the dependency assemblies embedded in this DLL (see the BundledDependency
    /// items in the project file) so that librawfilereader.dll can be deployed on its own.
    /// </summary>
    /// <remarks>
    /// The resolver is installed from a module initializer, which runs when the runtime
    /// activates this assembly, before any other code in it is compiled or run. That keeps
    /// it ahead of the first method whose JIT compilation needs a Thermo or OpenMcdf type.
    /// This class must not reference any type from the embedded assemblies itself.
    /// </remarks>
    internal static class BundledAssemblies
    {
        private const string ResourcePrefix = "bundled/";

        private static readonly Dictionary<string, Assembly> Loaded = new();

#pragma warning disable CA2255 // ModuleInitializer in a library is intentional here
        [ModuleInitializer]
#pragma warning restore CA2255
        internal static void Install()
        {
            var culture = new CultureInfo("en-US");
            CultureInfo.DefaultThreadCurrentCulture = culture;
            CultureInfo.CurrentCulture = culture;
            // hostfxr loads this library into its own isolated load context; resolve
            // dependencies there rather than in the default context.
            var self = typeof(BundledAssemblies).Assembly;
            var context = AssemblyLoadContext.GetLoadContext(self) ?? AssemblyLoadContext.Default;
            context.Resolving += Resolve;
        }

        private static Assembly Resolve(AssemblyLoadContext context, AssemblyName name)
        {
            if (name.Name == null)
            {
                return null;
            }

            // The binder can raise Resolving for the same name on several threads at once,
            // and loading the same assembly twice into one context throws.
            lock (Loaded)
            {
                if (Loaded.TryGetValue(name.Name, out var existing))
                {
                    return existing;
                }

                var self = typeof(BundledAssemblies).Assembly;
                using var stream = self.GetManifestResourceStream(ResourcePrefix + name.Name + ".dll");
                if (stream == null)
                {
                    return null;
                }

                var assembly = context.LoadFromStream(stream);
                Loaded[name.Name] = assembly;
                return assembly;
            }
        }
    }
}
