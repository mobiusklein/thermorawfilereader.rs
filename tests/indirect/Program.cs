using System;
using System.Buffers.Binary;
using System.Runtime.InteropServices;
using System.Text;
using librawfilereader;
using ThermoFisher.CommonCore.Data.Business;

// dotnet run --project tests/indirect -- [RAW with stored centroid masses]
unsafe
{
    static void Allocate(nuint size, RawVec* output)
    {
        output->Data = (byte*)NativeMemory.AllocZeroed(size);
        output->Len = output->Capacity = size;
    }

    delegate* unmanaged<delegate*<nuint, RawVec*, void>, void> setup = &Exports.SetForeignAllocateMemory;
    delegate* unmanaged<nint, int, nint> open = &Exports.Open;
    delegate* unmanaged<nint, int, RawVec*, RawVec*, RawVec*, RawVec*, RawVec*, uint> read =
        &Exports.AdvancedPacketDataIndirect;
    delegate* unmanaged<nint, void> close = &Exports.Close;
    setup(&Allocate);
    var file = args.Length == 0 ? "tests/data/small.RAW" : args[0];
    var path = Encoding.UTF8.GetBytes(file);
    nint token;
    fixed (byte* ptr = path) token = open((nint)ptr, path.Length);
    if (token == 0) throw new Exception("Open failed");
    try
    {
        using var reader = new RawFileReader(file);
        var accessor = reader.Manager.CreateThreadAccessor();
        accessor.SelectInstrument(Device.MS, 1);
        accessor.IncludeReferenceAndExceptionData = true;
        for (int scan = reader.FirstSpectrum(); scan <= reader.LastSpectrum(); scan++)
        {
            var expected = accessor.GetAdvancedPacketData(scan).CentroidData.Masses;
            if (expected == null || expected.Length < 3 || expected[0] == expected[1]) continue;
            RawVec noise = default, baseline = default, mass = default, charge = default, resolution = default;
            try
            {
                uint n = read(token, scan, &noise, &baseline, &mass, &charge, &resolution);
                if (n != expected.Length || mass.Len != n * sizeof(double)) throw new Exception("Wrong size");
                for (int i = 0; i < n; i++)
                {
                    long bits = BinaryPrimitives.ReadInt64LittleEndian(mass.AsSpan().Slice(i * sizeof(double)));
                    if (bits != BitConverter.DoubleToInt64Bits(expected[i])) throw new Exception($"Mass {i} differs");
                }
                Console.WriteLine($"Verified {n} masses");
                return;
            }
            finally
            {
                NativeMemory.Free(noise.Data);
                NativeMemory.Free(baseline.Data);
                NativeMemory.Free(mass.Data);
                NativeMemory.Free(charge.Data);
                NativeMemory.Free(resolution.Data);
            }
        }
        throw new Exception("No suitable scan");
    }
    finally { close(token); }
}
