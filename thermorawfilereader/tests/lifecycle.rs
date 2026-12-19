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
    std::thread::scope(|scope| {
        scope.spawn(|| {
            for _ in 0..32 {
                if let Some(scan) = survivor.get(0) {
                    assert!(scan.check());
                }
            }
        });
        close_all();
    });
    close_all();
    assert!(survivor.get(0).is_none());
    assert!(survivor.get_spectrum_data(0, false).is_none());
    assert!(survivor.get_raw_trailers_for(0).is_none());
    release(&b);
    drop(survivor);
    fs::remove_dir(scratch).unwrap();
}
