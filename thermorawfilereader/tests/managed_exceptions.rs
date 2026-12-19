use std::ffi::c_void;

use dotnetrawfilereader_sys::{RawVec, get_runtime};
use netcorehost::pdcstr;
use thermorawfilereader::RawFileReader;

// A .NET exception escaping an export ends the whole test process, so this
// test lives in its own binary. An out-of-range scan number makes CommonCore
// throw ArgumentOutOfRangeException; the export must return an empty buffer.
#[test]
fn exception_in_export_returns_empty_buffer() {
    let path = "../tests/data/small.RAW";
    let runtime = get_runtime();
    let open = runtime
        .get_function_with_unmanaged_callers_only::<fn(*const u8, i32) -> *mut c_void>(
            pdcstr!("librawfilereader.Exports, librawfilereader"),
            pdcstr!("Open"),
        )
        .unwrap();
    let describe = runtime
        .get_function_with_unmanaged_callers_only::<fn(*mut c_void, i32) -> RawVec<u8>>(
            pdcstr!("librawfilereader.Exports, librawfilereader"),
            pdcstr!("SpectrumDescriptionFor"),
        )
        .unwrap();
    let close = runtime
        .get_function_with_unmanaged_callers_only::<fn(*mut c_void)>(
            pdcstr!("librawfilereader.Exports, librawfilereader"),
            pdcstr!("Close"),
        )
        .unwrap();

    let token = open(path.as_ptr(), path.len() as i32);
    assert!(describe(token, 1_000_000).is_empty());
    assert!(!describe(token, 1).is_empty());
    close(token);

    // The process and the runtime are still usable.
    let reader = RawFileReader::open(path).unwrap();
    assert!(reader.get(0).is_some());
}
