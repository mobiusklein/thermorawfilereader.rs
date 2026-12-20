use thermorawfilereader::RawFileReader;

const EXCEPTION: u8 = 8;
const REFERENCE: u8 = 16;

#[test]
fn centroid_flags_identify_reference_and_exception_peaks() {
    let reader = RawFileReader::open("../tests/data/small.RAW").unwrap();
    let (mut peaks, mut flagged) = (0, 0);
    for index in 0..reader.len() {
        let data = reader.get_extended_spectrum_data(index, false).unwrap();
        let Some(mass) = data.view().mass() else { continue };
        let flags = data.flags().unwrap();
        assert_eq!(flags.len(), mass.len());
        peaks += mass.len();
        flagged += flags.iter().filter(|f| *f & (EXCEPTION | REFERENCE) != 0).count();
    }
    // CommonCore's GetCentroidStream(scan, false) returns 12,341 peaks for this file.
    assert_eq!((peaks, peaks - flagged), (12_890, 12_341));
}
