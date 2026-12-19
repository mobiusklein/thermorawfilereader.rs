use std::sync::Barrier;
use thermorawfilereader::RawFileReader;

#[test]
fn concurrent_first_use_across_readers() {
    let start = Barrier::new(4);
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                start.wait();
                let reader = RawFileReader::open("../tests/data/small.RAW").unwrap();
                for _ in 0..3 {
                    assert_eq!(reader.first_spectrum(), 1);
                    assert_eq!(reader.last_spectrum(), 48);
                    assert!(reader.get_raw_trailers_for(0).unwrap().check());
                    assert!(reader.get(0).unwrap().check());
                }
            });
        }
    });
}
