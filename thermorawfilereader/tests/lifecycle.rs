use netcorehost::pdcstr;
use std::fs;
use thermorawfilereader::RawFileReader;

// Keep CloseAll isolated in its own test process.
#[test]
fn release_handles() {
    let scratch = std::env::temp_dir().join(format!("raw-reader-{}", std::process::id()));
    fs::create_dir(&scratch).unwrap();
    let a = scratch.join("a.raw");
    let b = scratch.join("b.raw");
    let release = |path: &std::path::Path| {
        let renamed = scratch.join("released.raw");
        fs::rename(path, &renamed).unwrap();
        fs::remove_file(renamed).unwrap();
    };
    fs::copy("../tests/data/small.RAW", &b).unwrap();
    let survivor = RawFileReader::open(&b).unwrap();
    for _ in 0..4 {
        fs::copy(&b, &a).unwrap();
        let reader = RawFileReader::open(&a).unwrap();
        let other = RawFileReader::open(&a).unwrap();
        std::thread::scope(|scope| {
            scope.spawn(|| assert!(reader.get(0).is_some()));
            drop(other);
        });
        assert_eq!(reader.first_spectrum(), survivor.first_spectrum());
        drop(reader);
        release(&a);
    }
    fs::write(&a, b"invalid").unwrap();
    assert!(RawFileReader::open(&a).is_err());
    release(&a);
    let runtime = dotnetrawfilereader_sys::get_runtime();
    let close_all = runtime
        .get_function_with_unmanaged_callers_only::<fn()>(
            pdcstr!("librawfilereader.Exports, librawfilereader"),
            pdcstr!("CloseAll"),
        )
        .unwrap();
    close_all();
    close_all();
    release(&b);
    drop(survivor);
    fs::remove_dir(scratch).unwrap();
}
